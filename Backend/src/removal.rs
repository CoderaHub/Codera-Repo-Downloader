use super::*;
use std::os::windows::fs::MetadataExt;
fn ordinary(p: &Path) -> Result<()> {
    ensure!(
        p.symlink_metadata()?.file_attributes() & 0x400 == 0,
        "Links and junctions are protected"
    );
    Ok(())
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
        root.is_absolute() && p.parent() == Some(root.as_path()) && p.file_name().is_some(),
        "Invalid release path"
    );
    ordinary(&root)?;
    ordinary(&p)?;
    ensure!(
        p.canonicalize()?.parent() == Some(root.canonicalize()?.as_path()),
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
    let entries = inventory(&p)?;
    if done {
        ensure!(
            json!(entries) == row["result"]["hashes"],
            "Contents changed · files retained"
        )
    } else {
        let job: Job = serde_json::from_value(row["job"].clone())?;
        let mut names = std::collections::HashSet::new();
        for a in job.r.files.iter().filter(|a| a.selected) {
            names.insert(a.name.clone());
            names.insert(format!(".{}.partial", a.name));
            names.insert(format!(
                ".{}.validator.partial",
                crate::hex_digest(Sha256::digest(a.name.as_bytes()))
            ));
        }
        if job.docs {
            names.extend([
                format!("RELEASE-{}.md", safe(&job.r.tag)),
                "Checksums.sha256".into(),
                "Manifest.json".into(),
            ])
        }
        if job.html {
            names.insert("Release.html".into());
        }
        if job.links {
            names.insert("Release-Page.url".into());
        }
        ensure!(
            entries.keys().all(|k| names.contains(k)),
            "Unexpected files · folder retained"
        )
    }
    for k in entries.keys() {
        ordinary(&p.join(k))?
    }
    for k in entries.keys() {
        fs::remove_file(p.join(k))?
    }
    fs::remove_dir(p)?;
    Ok(())
}
#[tauri::command]
pub async fn remove_record(app: tauri::AppHandle, id: String, files: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<()> {
        let _guard = Guard::acquire(&app, &id)?;
        let db = database(&app)?;
        let data: String =
            db.query_row("SELECT body FROM history WHERE id=?1", [&id], |r| r.get(0))?;
        if files {
            delete_output(&serde_json::from_str(&data)?)?
        }
        db.execute("DELETE FROM history WHERE id=?1", [id])?;
        Ok(())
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
