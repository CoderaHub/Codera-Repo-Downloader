use super::*;
use std::os::windows::fs::MetadataExt;
fn ordinary(p: &Path) -> Result<()> {
    ensure!(
        p.symlink_metadata()?.file_attributes() & 0x400 == 0,
        "Links and junctions are protected"
    );
    Ok(())
}

type FileMap = std::collections::BTreeMap<String, String>;

const PROJECT_FILES: [&str; 6] = [
    "SOURCE-CLONE.md",
    "README.md",
    "GitHub-Repository.url",
    "GitHub-Releases.url",
    "Official-Website.url",
    "Download-Report.md",
];

// Root reports are shared by several releases. Never infer ownership from
// their names alone, and never adopt a file that was edited between runs.
fn fingerprint(path: &Path) -> Option<String> {
    ordinary(path).ok()?;
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 16 * 1024 * 1024 {
        return None;
    }
    Some(hash(fs::File::open(path).ok()?).ok()?.1)
}

pub(super) fn created_files(root: &Path, job: &Job) -> FileMap {
    let mut files = FileMap::new();
    let mut record = |name: &str| {
        if let Some(digest) = fingerprint(&root.join(name)) {
            files.insert(name.to_owned(), digest);
        }
    };
    if job.docs {
        record("SOURCE-CLONE.md");
        record("README.md");
    }
    if job.links {
        record("GitHub-Repository.url");
        record("GitHub-Releases.url");
        if Url::parse(&job.home)
            .is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.host().is_some())
        {
            record("Official-Website.url");
        }
    }
    files
}

pub(super) fn append_report(root: &Path, row: &mut Value, name: &str, line: &str) -> Result<()> {
    let path = root.join(name);
    let existed = path.try_exists()?;
    if existed {
        ordinary(&path)?;
    }
    let owned = !existed || fingerprint(&path).is_some_and(|d| row["projectFiles"][name] == d);
    let mut f = fs::OpenOptions::new()
        .append(true)
        .create_new(!existed)
        .open(&path)?;
    writeln!(f, "{line}")?;
    drop(f);
    if owned {
        if let Some(digest) = fingerprint(&path) {
            row["projectFiles"][name] = json!(digest);
        }
    }
    Ok(())
}

fn clean_project(root: &Path, files: &Value) -> Result<bool> {
    ordinary(root)?;
    let mut paths = Vec::new();
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // A sibling, a user file, an older untracked report or a junction
        // keeps the shared project folder and its context intact.
        if !PROJECT_FILES.contains(&name) || !fingerprint(&path).is_some_and(|d| files[name] == d) {
            return Ok(false);
        }
        paths.push(path);
    }
    for p in paths {
        ordinary(&p)?;
        fs::remove_file(p)?;
    }
    fs::remove_dir(root)?;
    Ok(true)
}
pub(super) fn delete_output(row: &Value) -> Result<()> {
    let root = PathBuf::from(s(row, "root"));
    let done = row["state"] == "done";
    if done && row["result"]["flat"] == true {
        ordinary(&root)?;
        let paths = flat::check(row)?;
        for p in &paths {
            ordinary(p)?
        }
        for p in paths {
            fs::remove_file(p)?
        }
        return Ok(());
    }
    let p = if done {
        PathBuf::from(s(&row["result"], "path"))
    } else {
        PathBuf::from(s(row, "folder"))
    };
    ensure!(
        root.is_absolute() && layout::valid_parent(&root, &p) && p.file_name().is_some(),
        "Invalid release path"
    );
    ordinary(&root)?;
    if !done {
        if let Some(cp) = row.get("packing") {
            let checkpoint: packing::Checkpoint = serde_json::from_value(cp.clone())?;
            return checkpoint.discard(&p, &s(&row["job"], "engine"));
        }
    }
    if !p.try_exists()? && !p.is_symlink() {
        return Ok(());
    }
    ordinary(&p)?;
    ensure!(
        p.canonicalize()?.parent() == Some(p.parent().context("Missing parent")?.canonicalize()?.as_path()),
        "Outside project"
    );
    if p.is_file() {
        ensure!(
            done && json!(audit_zip(&p)?) == row["result"]["hashes"],
            "Archive changed"
        );
        fs::remove_file(&p)?;
        return Ok(());
    }

    if !done {
        // Never hash a multi-GiB partial just to delete it. Match exactly the
        // writer's two private filenames, and only verified, unchanged outputs.
        let job: Job = serde_json::from_value(row["job"].clone())?;
        let mut private = std::collections::HashSet::new();
        for a in job.r.files.iter().filter(|a| a.selected) {
            private.insert(format!(".{}.partial", a.name));
            private.insert(format!(
                ".{}.validator.partial",
                crate::hex_digest(Sha256::digest(a.name.as_bytes()))
            ));
        }
        let mut paths = Vec::new();
        for entry in fs::read_dir(&p)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let path = entry.path();
            ordinary(&path)?;
            if private.contains(&name)
                || (row["written"][&name].is_string()
                    && row["written"][&name] == hash(fs::File::open(&path)?)?.1)
            {
                paths.push(path);
            }
        }
        for path in paths {
            ordinary(&path)?;
            fs::remove_file(path)?;
        }
        if fs::read_dir(&p)?.next().is_none() {
            fs::remove_dir(&p)?;
        }
        return Ok(());
    }
    let entries = inventory(&p)?;
    ensure!(
        json!(entries) == row["result"]["hashes"],
        "Contents changed · files retained"
    );
    for k in entries.keys() {
        ordinary(&p.join(k))?
    }
    for k in entries.keys() {
        fs::remove_file(p.join(k))?
    }
    fs::remove_dir(p)?;
    Ok(())
}

fn remove_saved(db: &rusqlite::Connection, id: &str, files: bool) -> Result<bool> {
    use rusqlite::OptionalExtension;
    let record: Option<String> = db
        .query_row("SELECT body FROM history WHERE id=?1", [id], |r| r.get(0))
        .optional()?;
    // Queued jobs have no row yet. Resolve only from storage, never from a UI path.
    let Some(data) = record else {
        return Ok(false);
    };
    let row: Value = serde_json::from_str(&data)?;
    let mut retained = false;
    if files && row["manualLink"]==true { retained=true; } else if files && !row["job"]["hub"].is_null() {
        retained=hf::remove(db,&row)?;
    } else if files {
        let root = PathBuf::from(s(&row, "root"));
        let shared: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM history WHERE id<>?1 AND json_extract(body,'$.root')=?2 COLLATE NOCASE)",
            rusqlite::params![id, s(&row, "root")], |r| r.get(0),
        )?;
        delete_output(&row)?;
        if row["state"] != "done" && Path::new(&s(&row, "folder")).is_dir() {
            retained = true;
        }
        if !shared
            && row["smart"] != true
            && root.is_dir()
            && root.parent() == Some(Path::new(&s(&row["job"], "dir")))
        {
            retained |= !clean_project(&root, &row["projectFiles"])?;
        }
    }
    ensure!(
        db.execute("DELETE FROM history WHERE id=?1 AND body=?2", [id, &data])? == 1,
        "History changed during removal. Refresh and retry."
    );
    Ok(retained)
}

#[tauri::command]
pub async fn remove_record(app: tauri::AppHandle, id: String, files: bool) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<bool> {
        let _guard = Guard::acquire(&app, &id)?;
        remove_saved(&database(&app)?, &id, files)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
#[derive(Default)]
pub struct Active(std::sync::Mutex<std::collections::HashSet<String>>);
pub struct Guard(tauri::AppHandle, String);
impl Guard {
    pub fn acquire(app: &tauri::AppHandle, id: &str) -> Result<Self> {
        ensure!(
            app.state::<Active>()
                .0
                .lock()
                .unwrap()
                .insert(id.to_owned()),
            "Busy"
        );
        Ok(Self(app.clone(), id.to_owned()))
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        self.0.state::<Active>().0.lock().unwrap().remove(&self.1);
    }
}
#[cfg(test)]
#[test]
fn protect_siblings_and_modified_files() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "delete-test")?;
    let p = new_dir(&root, "v1")?;
    let sibling = new_dir(&root, "v2")?;
    fs::write(p.join("file"), b"abc")?;
    let row = json!({"root":root,"state":"done","result":{"path":p,"hashes":inventory(&p)?}});
    fs::write(p.join("other"), b"mine")?;
    assert!(delete_output(&row).is_err());
    assert!(p.join("file").exists());
    fs::remove_file(p.join("other"))?;
    delete_output(&row)?;
    assert!(!p.exists() && sibling.exists());
    fs::remove_dir(sibling)?;
    fs::remove_dir(root)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interrupted(root: &Path, folder: &Path) -> Result<Value> {
        let job: Job = serde_json::from_value(json!({
            "id":"one","name":"snapshot","repo":"demo/repo","dir":root.parent().unwrap(),
            "home":"","branch":"main","batch":"batch","engine":"zip","parallel":1,
            "speed":0,"docs":true,"links":true,"ar":false,
            "r":{"tag":"no-published-release","date":"","pre":false,"latest":false,"body":"",
                 "files":[{"name":"Source.zip","selected":true,"source":true,
                           "url":"https://api.github.com/repos/demo/repo/zipball/main","digest":"","size":0}]}
        }))?;
        fs::write(root.join("README.md"), "header")?;
        fs::write(root.join("GitHub-Repository.url"), "test")?;
        fs::write(folder.join(".Source.zip.partial"), "half")?;
        fs::write(
            folder.join(format!(
                ".{}.validator.partial",
                hex_digest(Sha256::digest(b"Source.zip"))
            )),
            "tag",
        )?;
        let mut row = json!({"job":job,"root":root,"folder":folder,"state":"cancelled",
                            "projectFiles":created_files(root, &job)});
        append_report(root, &mut row, "README.md", "first run")?;
        append_report(root, &mut row, "Download-Report.md", "partial")?;
        Ok(row)
    }

    #[test]
    fn list_only_keeps_download_and_disk_mode_removes_private_files() -> Result<()> {
        let db = open_library(Path::new(":memory:"))?;
        let root = new_dir(&std::env::temp_dir(), "delete-snapshot")?;
        let folder = new_dir(&root, "snapshot")?;
        let row = interrupted(&root, &folder)?;
        for files in [false, true] {
            db.execute("INSERT INTO history VALUES('one', ?1)", [row.to_string()])?;
            assert!(!remove_saved(&db, "one", files)?);
            assert_eq!(folder.join(".Source.zip.partial").exists(), !files);
            assert_eq!(root.exists(), !files);
            assert_eq!(
                db.query_row("SELECT count(*) FROM history", [], |r| r.get::<_, i64>(0))?,
                0
            );
        }
        assert!(!remove_saved(&db, "never-started", true)?);
        Ok(())
    }

    #[test]
    fn manual_files_and_edited_reports_are_never_adopted() -> Result<()> {
        let db = open_library(Path::new(":memory:"))?;
        let root = new_dir(&std::env::temp_dir(), "delete-mixed")?;
        let folder = new_dir(&root, "snapshot")?;
        let mut row = interrupted(&root, &folder)?;
        fs::write(root.join("README.md"), "my notes")?;
        append_report(&root, &mut row, "README.md", "second run")?;
        fs::write(folder.join("manual.partial"), "keep")?;
        fs::write(folder.join("Source.zip"), "changed")?;
        row["written"]["Source.zip"] = json!(hex_digest(Sha256::digest(b"original")));
        db.execute("INSERT INTO history VALUES('one', ?1)", [row.to_string()])?;
        assert!(remove_saved(&db, "one", true)?);
        assert!(!folder.join(".Source.zip.partial").exists());
        assert_eq!(fs::read(folder.join("manual.partial"))?, b"keep");
        assert_eq!(fs::read(folder.join("Source.zip"))?, b"changed");
        fs::remove_dir_all(folder)?;
        assert!(!clean_project(&root, &row["projectFiles"])?);
        assert!(fs::read_to_string(root.join("README.md"))?.starts_with("my notes"));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn removes_only_the_reserved_staging_file_after_interrupted_packing() -> Result<()> {
        let root = new_dir(&std::env::temp_dir(), "delete-staging")?;
        let folder = new_dir(&root, "release")?;
        fs::write(folder.join("a"), "verified")?;
        let cp = packing::Checkpoint::new(inventory(&folder)?, 8, 1, "Stable");
        let row = json!({"job":{"engine":"zip"},"root":root,"folder":folder,"packing":cp,"state":"failed"});
        let staged = root.join(format!(
            ".{}.zip",
            row["packing"]["nonce"].as_str().unwrap()
        ));
        fs::write(&staged, b"incomplete")?;
        fs::write(root.join(".other.zip"), b"keep")?;
        delete_output(&row)?;
        assert!(!staged.exists() && !folder.exists());
        assert_eq!(fs::read(root.join(".other.zip"))?, b"keep");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
