//! Portable project history. Never persist account/session objects or absolute paths.
use super::*;
use rusqlite::{params, Connection, OpenFlags};
use std::sync::Mutex;
static WRITE: Mutex<()> = Mutex::new(());
fn open(path: &Path, new: bool, write: bool) -> Result<Connection> {
    if new {
        fs::File::create_new(path)?;
    }
    catalog::ordinary(path, false)?;
    for ext in ["-wal", "-shm", "-journal"] {
        let side = path.with_file_name(format!(
            "{}{ext}",
            path.file_name().unwrap().to_string_lossy()
        ));
        ensure!(
            side.symlink_metadata().is_err(),
            "Database has active sidecars"
        );
    }
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let db = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON;")?;
    if new {
        db.execute_batch("PRAGMA journal_mode=DELETE;BEGIN;
 PRAGMA application_id=1129464898; PRAGMA user_version=1;
 CREATE TABLE project(id TEXT PRIMARY KEY,repo TEXT);
 CREATE TABLE events(id INTEGER PRIMARY KEY,at INTEGER DEFAULT(unixepoch()),kind TEXT,tag TEXT,details TEXT);
 CREATE TABLE files(tag TEXT,path TEXT,digest TEXT,PRIMARY KEY(tag,path));
 CREATE TABLE releases(tag TEXT PRIMARY KEY,manifest TEXT);
 COMMIT;")?;
    } else {
        ensure!(
            db.query_row("PRAGMA application_id", [], |r| r.get::<_, i64>(0))? == 1129464898
                && matches!(
                    db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?,
                    1 | 2
                ),
            "Unknown database version"
        );
        ensure!(
            db.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE type IN ('trigger','view')",
                [],
                |r| r.get::<_, i64>(0)
            )? == 0,
            "Unsupported schema"
        );
    }
    Ok(db)
}
pub fn manifest(path: &Path) -> Result<String> {
    let db = open(path, false, false)?;
    Ok(db.query_row(
        "SELECT manifest FROM releases WHERE length(CAST(manifest AS BLOB))<=8388608",
        [],
        |r| r.get(0),
    )?)
}
fn record(
    path: &Path,
    repo: &str,
    tag: &str,
    kind: &str,
    details: &Value,
    files: &Value,
    body: Option<&str>,
) -> Result<()> {
    let _guard = WRITE.lock().unwrap();
    let new = !path.try_exists()?;
    if body.is_some() && !new {
        ensure!(
            manifest(path)? == body.unwrap(),
            "Release database conflict"
        );
        return Ok(());
    }
    let mut db = open(path, new, true)?;
    let tx = db.transaction()?;
    if tx.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? == 1 {
        tx.execute_batch(
            "CREATE INDEX IF NOT EXISTS events_tag_time ON events(tag,at); PRAGMA user_version=2;",
        )?;
    }
    if new {
        tx.execute(
            "INSERT INTO project VALUES(?1,?2)",
            params![uuid::Uuid::new_v4().to_string(), repo],
        )?;
    }
    let owner: String = tx.query_row("SELECT repo FROM project", [], |r| r.get(0))?;
    ensure!(
        repo.is_empty() || owner.eq_ignore_ascii_case(repo),
        "Project database belongs to another repository"
    );
    tx.execute(
        "INSERT INTO events(kind,tag,details) VALUES(?1,?2,?3)",
        params![kind, tag, details.to_string()],
    )?;
    if let Some(text) = body {
        tx.execute("INSERT INTO releases VALUES(?1,?2)", params![tag, text])?;
    }
    if let Some(map) = files.as_object() {
        let mut stmt = tx.prepare("INSERT OR REPLACE INTO files VALUES(?1,?2,?3)")?;
        for (k, v) in map {
            if let Some(d) = v.as_str() {
                stmt.execute(params![tag, k, d])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}
pub fn project(
    root: &Path,
    repo: &str,
    tag: &str,
    kind: &str,
    details: &Value,
    files: &Value,
) -> Result<()> {
    layout::safe_root(root)?;
    record(
        &root.join("Project.crdb"),
        repo,
        tag,
        kind,
        details,
        files,
        None,
    )
}
pub fn release(folder: &Path, repo: &str, tag: &str, body: &str) -> Result<String> {
    let path = folder.join("Release.crdb");
    let data: Value = serde_json::from_str(body)?;
    record(
        &path,
        repo,
        tag,
        "download",
        &json!({"bytes":data["bytes"]}),
        &data["hashes"],
        Some(body),
    )?;
    Ok(hash(fs::File::open(path)?)?.1)
}
pub fn history(root: &Path) -> Result<Value> {
    let db = open(&root.join("Project.crdb"), false, false)?;
    let mut q = db.prepare("SELECT at,kind,tag FROM events ORDER BY id DESC LIMIT 200")?;
    let events=q.query_map([],|r|Ok(json!({"at":r.get::<_,i64>(0)?,"kind":r.get::<_,String>(1)?,"tag":r.get::<_,String>(2)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!(events))
}
#[test]
fn portable_history_and_conflict() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "portable-crdb")?;
    project(&root, "a/b", "v1", "download", &json!({}), &Value::Null)?;
    project(&root, "a/b", "", "repair", &json!({}), &Value::Null)?;
    assert_eq!(history(&root)?.as_array().unwrap().len(), 2);
    assert!(project(&root, "c/d", "", "repair", &Value::Null, &Value::Null).is_err());
    let digest = release(&root, "a/b", "v1", "{}")?;
    assert_eq!(release(&root, "a/b", "v1", "{}")?, digest);
    assert!(release(&root, "a/b", "v1", "{\"x\":2}").is_err());
    assert_eq!(fs::read_dir(&root)?.count(), 2);
    fs::remove_dir_all(root)?;
    Ok(())
}
pub fn identify(root: &Path) -> Result<(String, bool)> {
    let db = open(&root.join("Project.crdb"), false, false)?;
    let repo: String = db.query_row("SELECT repo FROM project", [], |r| r.get(0))?;
    Ok((
        repository(&repo)?,
        root.join("HuggingFace-Repository.url").exists()
            || db.query_row(
                "SELECT EXISTS(SELECT 1 FROM events WHERE kind='hub')",
                [],
                |r| r.get::<_, bool>(0),
            )?,
    ))
}
pub fn validate(root: &Path, repo: &str) -> Result<()> {
    let db = open(&root.join("Project.crdb"), false, false)?;
    let owner: String = db.query_row("SELECT repo FROM project", [], |r| r.get(0))?;
    ensure!(
        owner.eq_ignore_ascii_case(repo),
        "Project database belongs to another repository"
    );
    ensure!(
        db.query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0))? == "ok",
        "Database integrity error"
    );
    Ok(())
}
pub fn recover(root: &Path, repo: &str, files: &Value) -> Result<Value> {
    layout::safe_root(root)?;
    let target = root.join("Project.crdb");
    let path = if target.try_exists()? {
        root.join(format!("Recovered-{}.crdb", uuid::Uuid::new_v4()))
    } else {
        target
    };
    record(
        &path,
        repo,
        "",
        "rebuild",
        &json!({"files":files.as_object().map(|m|m.len())}),
        files,
        None,
    )?;
    Ok(json!(path))
}
#[test]
fn recovery_preserves_existing_database() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "recover")?;
    recover(&root, "a/b", &json!({"a":"b"}))?;
    validate(&root, "a/b")?;
    assert!(validate(&root, "a/c").is_err());
    let old = fs::read(root.join("Project.crdb"))?;
    let out = recover(&root, "a/b", &json!({}))?;
    assert_ne!(out, json!(root.join("Project.crdb")));
    assert_eq!(old, fs::read(root.join("Project.crdb"))?);
    fs::remove_dir_all(root)?;
    Ok(())
}

pub fn was_snapshot(root: &Path) -> bool {
    open(&root.join("Project.crdb"), false, false)
        .and_then(|db| {
            Ok(db.query_row(
                "SELECT EXISTS(SELECT 1 FROM events WHERE tag=?1 AND kind IN ('done','update'))",
                [format::SNAPSHOT_TAG],
                |r| r.get(0),
            )?)
        })
        .unwrap_or(false)
}
#[test]
fn first_release_preserves_snapshot() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "transition")?;
    let dir = layout::destination(&root, false, format::SNAPSHOT_TAG)?;
    fs::write(dir.join("Source.zip"), "original")?;
    project(
        &root,
        "owner/repo",
        format::SNAPSHOT_TAG,
        "done",
        &Value::Null,
        &Value::Null,
    )?;
    assert!(was_snapshot(&root) && !root.join("Releases").exists());
    let releases = layout::destination(&root, false, "v1")?;
    assert_eq!(releases, root.join("Releases"));
    assert_eq!(fs::read(dir.join("Source.zip"))?, b"original");
    fs::remove_dir_all(root)?;
    Ok(())
}

// Private recovery copies live in the application library, never in the repository.
pub fn checkpoint(app: &tauri::AppHandle, root: &Path, repo: &str) -> Result<()> {
    let db = database(app)?;
    backup(&db, root, repo)
}
fn backup(db: &Connection, root: &Path, repo: &str) -> Result<()> {
    let _guard = WRITE.lock().unwrap();
    let path = root.join("Project.crdb");
    validate(root, repo)?;
    ensure!(
        path.metadata()?.len() <= 64 << 20,
        "Project database exceeds backup limit"
    );
    let bytes = fs::read(path)?;
    let digest = hash(&bytes[..])?.1;
    db.execute_batch("CREATE TABLE IF NOT EXISTS project_recovery(root TEXT PRIMARY KEY,repo TEXT,digest TEXT,data BLOB)")?;
    db.execute(
        "INSERT OR REPLACE INTO project_recovery VALUES(?1,?2,?3,?4)",
        params![root.to_string_lossy(), repo, digest, bytes],
    )?;
    Ok(())
}
pub fn restore(db: &Connection, root: &Path, repo: &str) -> Result<bool> {
    let _guard = WRITE.lock().unwrap();
    layout::safe_root(root)?;
    let target = root.join("Project.crdb");
    if validate(root, repo).is_ok() {
        return Ok(false);
    }
    if target.try_exists()? {
        catalog::ordinary(&target, false)?;
        // Do not replace a valid foreign database, a newer schema or an unrelated file.
        let mut h = [0u8; 100];
        fs::File::open(&target)?.read_exact(&mut h)?;
        ensure!(
            h[68..72] == 1129464898u32.to_be_bytes()
                && (h[60..64] == 1u32.to_be_bytes() || h[60..64] == 2u32.to_be_bytes()),
            "Unrecognized database; keep original"
        );
        if let Ok((owner, _)) = identify(root) {
            ensure!(owner.eq_ignore_ascii_case(repo), "Repository mismatch");
        }
    }
    for suffix in ["-wal", "-shm", "-journal"] {
        ensure!(
            !root.join(format!("Project.crdb{suffix}")).try_exists()?,
            "Database in use"
        );
    }
    let (digest, data): (String, Vec<u8>) = db
        .query_row(
            "SELECT digest,data FROM project_recovery WHERE root=?1 AND repo=?2 COLLATE NOCASE",
            params![root.to_string_lossy(), repo],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .context("No matching recovery copy")?;
    ensure!(hash(&data[..])?.1 == digest, "Bad recovery copy");
    let id = uuid::Uuid::new_v4();
    let temp = root.join(format!(".recover-{id}"));
    let old = root.join(format!("Damaged-{id}.crdb"));
    let mut file = fs::File::create_new(&temp)?;
    let result = (|| -> Result<()> {
        file.write_all(&data)?;
        file.sync_all()?;
        drop(file);
        let check = open(&temp, false, false)?;
        ensure!(
            check.query_row("PRAGMA integrity_check(1)", [], |r| r.get::<_, String>(0))? == "ok",
            "Invalid backup"
        );
        ensure!(
            check
                .query_row("SELECT repo FROM project", [], |r| r.get::<_, String>(0))?
                .eq_ignore_ascii_case(repo),
            "Wrong backup"
        );
        drop(check);
        let had = target.try_exists()?;
        if had {
            layout::move_new(&target, &old)?;
        }
        if let Err(e) = layout::move_new(&temp, &target) {
            if had {
                layout::move_new(&old, &target)?;
            }
            return Err(e);
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map(|_| true)
}
#[test]
fn restore_verified_and_preserve_damage() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "restore")?;
    let db = Connection::open_in_memory()?;
    project(
        &root,
        "owner/name",
        "v1",
        "done",
        &Value::Null,
        &Value::Null,
    )?;
    backup(&db, &root, "owner/name")?;
    let path = root.join("Project.crdb");
    fs::OpenOptions::new()
        .write(true)
        .open(&path)?
        .set_len(100)?;
    assert!(restore(&db, &root, "other/name").is_err());
    assert!(restore(&db, &root, "owner/name")?);
    assert_eq!(history(&root)?.as_array().unwrap().len(), 1);
    assert_eq!(fs::read_dir(&root)?.count(), 2);
    fs::remove_dir_all(root)?;
    Ok(())
}

pub fn details(root: &Path) -> Result<Value> {
    let db = open(&root.join("Project.crdb"), false, false)?;
    Ok(db.query_row("SELECT id,repo,(SELECT count(*) FROM files),(SELECT count(*) FROM events),(SELECT user_version FROM pragma_user_version) FROM project",[],|r|Ok(json!({"id":r.get::<_,String>(0)?,"repo":r.get::<_,String>(1)?,"files":r.get::<_,i64>(2)?,"events":r.get::<_,i64>(3)?,"version":r.get::<_,i64>(4)?})))?)
}
