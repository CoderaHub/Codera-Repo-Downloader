//! Verified local reuse only. Never share mutable file links across project roots.
use super::*;
use rusqlite::Connection;

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name
            .split(['\\', '/'])
            .all(|s| !s.is_empty() && !matches!(s, "." | "..") && !s.contains(':'))
}
pub fn index(db: &Connection, id: &str, row: &Value) -> Result<()> {
    if row["state"] != "done" {
        return Ok(());
    }
    let dir = PathBuf::from(s(&row["result"], "path"));
    if !dir.is_dir() {
        return Ok(());
    }
    if let Some(map) = row["result"]["hashes"].as_object() {
        let mut statement = db.prepare_cached("INSERT OR IGNORE INTO objects VALUES(?1,?2,?3)")?;
        for (key, v) in map {
            if !valid(key) {
                continue;
            }
            if let Some(d) = v.as_str().filter(|v| v.len() == 64) {
                statement.execute(rusqlite::params![
                    d.to_ascii_lowercase(),
                    id,
                    dir.join(key).to_string_lossy()
                ])?;
            }
        }
    }
    Ok(())
}
fn copy_file(db: &Connection, d: &str, size: u64, dest: &Path) -> Result<bool> {
    if dest.try_exists()? || size == 0 {
        return Ok(false);
    }
    let mut q=db.prepare("SELECT path FROM objects JOIN history ON history.id=objects.job WHERE digest=?1 AND json_extract(body,'$.state')='done' LIMIT 16")?;
    let rows = q.query_map([d], |r| r.get::<_, String>(0))?;
    for src in rows {
        let p = PathBuf::from(src?);
        if p == dest
            || !p.is_absolute()
            || !p.metadata().is_ok_and(|m| m.len() == size)
            || catalog::ordinary(&p, false).is_err()
            || layout::safe_root(p.parent().context("Invalid object")?).is_err()
        {
            continue;
        }
        let Ok(mut input) = fs::File::open(&p) else {
            continue;
        };
        let tmp = dest.with_file_name(format!(".{}.reuse.partial", uuid::Uuid::new_v4()));
        let result = (|| -> Result<()> {
            let mut target = fs::File::create_new(&tmp)?;
            let mut sha = Sha256::new();
            let mut buf = vec![0; 256 * 1024];
            let mut bytes = 0;
            loop {
                let n = input.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                bytes += n as u64;
                ensure!(bytes <= size, "Changed file");
                sha.update(&buf[..n]);
                target.write_all(&buf[..n])?;
            }
            ensure!(
                bytes == size && hex_digest(sha.finalize()) == d,
                "Local file changed"
            );
            target.sync_all()?;
            drop(target);
            layout::move_new(&tmp, dest)
        })();
        if result.is_ok() {
            return Ok(true);
        }
        let _ = fs::remove_file(tmp);
    }
    Ok(false)
}
pub async fn find(app: &tauri::AppHandle, a: &Asset, path: &Path) -> bool {
    let Some(d) = a
        .digest
        .strip_prefix("sha256:")
        .filter(|d| d.len() == 64 && d.bytes().all(|x| x.is_ascii_hexdigit()))
    else {
        return false;
    };
    let (app, d, size, dest) = (app.clone(), d.to_lowercase(), a.size, path.to_owned());
    tokio::task::spawn_blocking(move || {
        database(&app).and_then(|db| copy_file(&db, &d, size, &dest))
    })
    .await
    .is_ok_and(|v| v.unwrap_or(false))
}
#[test]
fn verify_cross_project_reuse() -> Result<()> {
    let db = open_library(Path::new(":memory:"))?;
    let dir = new_dir(&std::env::temp_dir(), "reuse")?;
    fs::write(dir.join("one"), "demo")?;
    let d = hash(&b"demo"[..])?.1;
    let row = json!({"state":"done","result":{"path":dir,"hashes":{"one":d}}});
    db.execute("INSERT INTO history VALUES('1',?1)", [row.to_string()])?;
    index(&db, "1", &row)?;
    assert!(copy_file(&db, &d, 4, &dir.join("two"))?);
    fs::write(dir.join("one"), "edit")?;
    assert!(!copy_file(&db, &d, 4, &dir.join("three"))?);
    assert_eq!(fs::read(dir.join("two"))?, b"demo");
    fs::remove_dir_all(dir)?;
    Ok(())
}
