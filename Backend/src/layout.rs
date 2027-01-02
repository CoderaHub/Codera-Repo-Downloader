use super::*;

pub(super) fn safe_root(root: &Path) -> Result<()> {
    ensure!(
        root.is_absolute() && root.parent().is_some(),
        "Invalid project"
    );
    for p in root.ancestors().filter(|p| p.parent().is_some()) {
        catalog::ordinary(p, true)?;
    }
    Ok(())
}

pub(super) fn destination(root: &Path, direct: bool, tag: &str) -> Result<PathBuf> {
    safe_root(root)?;
    if direct || tag == format::SNAPSHOT_TAG {
        return Ok(root.to_owned());
    }
    let out = root.join("Releases");
    match fs::create_dir(&out) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.into()),
        _ => {}
    }
    catalog::ordinary(&out, true)?;
    Ok(out)
}

pub(super) fn valid_parent(root: &Path, path: &Path) -> bool {
    let nested = root.join("Releases");
    safe_root(root).is_ok()
        && (path.parent() == Some(root)
            || (path.parent() == Some(nested.as_path())
                && catalog::ordinary(&nested, true).is_ok()))
}

fn candidate(root: &Path, row: &Value) -> Result<Option<PathBuf>> {
    let r = &row["job"]["r"];
    let p = PathBuf::from(s(&row["result"], "path"));
    if row["state"] != "done"
        || !row["job"]["hub"].is_null()
        || row["result"]["flat"] == true
        || r["direct"] == true
        || r["tag"] == format::SNAPSHOT_TAG
        || r["tag"].as_str().is_none()
        || p.parent() != Some(root)
    {
        return Ok(None);
    }
    let name = p.file_name().context("Invalid release")?;
    ensure!(
        !name.to_string_lossy().eq_ignore_ascii_case("Releases"),
        "Reserved name"
    );
    catalog::ordinary(&p, p.is_dir())?;
    let target = root.join("Releases").join(name);
    ensure!(
        target.symlink_metadata().is_err() && !target.try_exists()?,
        "Already exists: {}",
        target.display()
    );
    Ok(Some(p))
}

#[cfg(windows)]
pub(super) fn move_new(from: &Path, to: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileW(from: *const u16, to: *const u16) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    // MoveFileW fails atomically if the destination already exists.
    if unsafe { MoveFileW(wide(from).as_ptr(), wide(to).as_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

fn organize<G>(
    db: &mut rusqlite::Connection,
    guard: impl Fn(&str) -> Result<G>,
    root: &Path,
    expected: Option<Vec<String>>,
) -> Result<Vec<String>> {
    safe_root(root)?;
    let dest = root.join("Releases");
    if dest.try_exists()? {
        catalog::ordinary(&dest, true)?
    }

    let mut items = Vec::new();
    {
        let mut q=db.prepare("SELECT id,body FROM history WHERE json_extract(body,'$.root')=?1 COLLATE NOCASE ORDER BY id")?;
        let rows = q.query_map([root.to_string_lossy().as_ref()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        for record in rows {
            let (id, body) = record?;
            let row: Value = serde_json::from_str(&body)?;
            ensure!(row["state"] != "active", "Finish active downloads first");
            if row["result"]["flat"] == true
                && row["result"]["path"] == json!(root)
                && row["state"] == "done"
                && row["job"]["hub"].is_null()
                && row["job"]["r"]["direct"] != true
                && row["job"]["r"]["tag"] != format::SNAPSHOT_TAG
            {
                let paths = flat::check(&row)?;
                for p in &paths {
                    catalog::ordinary(p, false)?;
                    ensure!(
                        !dest.join(p.file_name().unwrap()).try_exists()?,
                        "File already exists"
                    );
                }
                items.push((id, body, row, paths));
            } else if let Some(p) = candidate(root, &row)? {
                items.push((id, body, row, vec![p]))
            }
        }
    }
    let names: Vec<_> = items
        .iter()
        .flat_map(|(_, _, _, paths)| paths.iter())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let Some(expected) = expected else {
        return Ok(names);
    };
    ensure!(expected == names, "Project changed. Preview again");
    if items.is_empty() {
        return Ok(names);
    }
    let mut guards = Vec::new();
    for (id, _, row, _) in &items {
        guards.push(guard(id)?);
        maintenance::verify_row(row)?;
    }
    destination(root, false, "release")?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    repair::init(&tx)?;
    let mut records = vec![];
    let mut moved = Vec::new();
    let result = (|| -> Result<()> {
        for (id, body, mut row, paths) in items {
            safe_root(&dest)?;
            if row["result"]["flat"] == true {
                row["result"]["path"] = json!(dest);
            } else {
                let p = candidate(root, &row)?.context("Invalid release")?;
                row["result"]["path"] = json!(dest.join(p.file_name().unwrap()));
            }
            if let Some(folder) = row["folder"]
                .as_str()
                .and_then(|f| Path::new(f).file_name())
            {
                row["folder"] = json!(dest.join(folder));
            }
            ensure!(
                tx.execute(
                    "UPDATE history SET body=?1 WHERE id=?2 AND body=?3",
                    rusqlite::params![row.to_string(), id, body]
                )? == 1,
                "Record changed"
            );
            records.push(json!({"id":id,"before":body,"after":row.to_string(),"paths":paths}));
            tx.execute("DELETE FROM objects WHERE job=?1", [&id])?;
            reuse::index(&tx, &id, &row)?;
            for p in paths {
                catalog::ordinary(&p, p.is_dir())?;
                let target = dest.join(p.file_name().unwrap());
                move_new(&p, &target)?;
                moved.push((p, target));
            }
        }
        tx.execute(
            "INSERT INTO repairs(id,root,steps,state) VALUES(?1,?2,?3,'organized')",
            rusqlite::params![
                uuid::Uuid::new_v4().to_string(),
                root.to_string_lossy(),
                serde_json::to_string(&records)?
            ],
        )?;
        tx.commit()?;
        Ok(())
    })();
    if let Err(error) = result {
        let mut failures = Vec::new();
        for (p, target) in moved.into_iter().rev() {
            if move_new(&target, &p).is_err() {
                failures.push(target)
            }
        }
        ensure!(failures.is_empty(), "Restore manually: {failures:?}");
        return Err(error);
    }
    Ok(names)
}

#[tauri::command]
pub async fn organize_releases(
    app: tauri::AppHandle,
    root: String,
    expected: Option<Vec<String>>,
) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _lock = hf::try_lock_root(Path::new(&root))?;
        let mut db = database(&app)?;
        organize::check_no_pending_jobs(&db, Path::new(&root))?;
        organize(
            &mut db,
            |id| removal::Guard::acquire(&app, id),
            Path::new(&root),
            expected,
        )
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[test]
fn release_layout_guards() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "release-layout")?;
    let nested = destination(&root, false, "v1")?;
    assert_eq!(nested, root.join("Releases"));
    assert_eq!(destination(&root, false, format::SNAPSHOT_TAG)?, root);
    let old = root.join("one.zip");
    let new = nested.join("one.zip");
    fs::write(&old, b"original")?;
    let row = json!({"state":"done","job":{"r":{"tag":"v1"}},"result":{"path":old}});
    assert_eq!(candidate(&root, &row)?, Some(old.clone()));
    assert!(valid_parent(&root, &new) && valid_parent(&root, &old));
    assert!(!valid_parent(&root, &root.join("other/one.zip")));
    move_new(&old, &new)?;
    fs::write(&old, b"manual")?;
    assert!(move_new(&old, &new).is_err() && candidate(&root, &row).is_err());
    assert_eq!(fs::read(&new)?, b"original");
    assert_eq!(fs::read(&old)?, b"manual");
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn migrate_tracked_only_and_recheck() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "layout-case")?;
    let mut db = open_library(Path::new(":memory:"))?;
    let old = new_dir(&root, "Demo v1")?;
    fs::write(old.join("demo.txt"), "original")?;
    fs::write(root.join("private.txt"), "manual")?;
    let row = json!({"job":{"r":{"tag":"v1"}},"root":root,"state":"done","folder":old,
        "result":{"path":old,"hashes":inventory(&old)?}});
    db.execute("INSERT INTO history VALUES('one',?1)", [row.to_string()])?;
    let mut run = |names| organize(&mut db, |_| Ok(()), &root, names);
    let names = run(None)?;
    assert_eq!(names, vec!["Demo v1"]);
    fs::write(old.join("demo.txt"), "modified")?;
    assert!(run(Some(names.clone())).is_err());
    assert!(old.exists());
    fs::write(old.join("demo.txt"), "original")?;
    assert_eq!(run(Some(names.clone()))?, names);
    assert!(run(None)?.is_empty());
    assert!(root.join("Releases/Demo v1/demo.txt").is_file());
    assert_eq!(fs::read(root.join("private.txt"))?, b"manual");
    let saved: String = db.query_row("SELECT body FROM history", [], |r| r.get(0))?;
    maintenance::verify_row(&serde_json::from_str(&saved)?)?;
    let id: String = db.query_row("SELECT id FROM repairs WHERE state='organized'", [], |r| {
        r.get(0)
    })?;
    restore(&mut db, &root, &id, |_| Ok(()))?;
    assert_eq!(fs::read(old.join("demo.txt"))?, b"original");
    fs::remove_dir_all(root)?;
    Ok(())
}

pub(super) fn restore<G>(
    db: &mut rusqlite::Connection,
    root: &Path,
    key: &str,
    guard: impl Fn(&str) -> Result<G>,
) -> Result<()> {
    let dest = root.join("Releases");
    safe_root(&dest)?;
    let raw: String = db.query_row(
        "SELECT steps FROM repairs WHERE id=?1 AND state='organized' AND root=?2",
        rusqlite::params![key, root.to_string_lossy()],
        |r| r.get(0),
    )?;
    let entries: Vec<Value> = serde_json::from_str(&raw)?;
    let mut guards = vec![];
    let mut pending = vec![];
    for entry in &entries {
        guards.push(guard(&s(entry, "id"))?);
        let row: Value = serde_json::from_str(&s(entry, "after"))?;
        maintenance::verify_row(&row)?;
        for p in serde_json::from_value::<Vec<PathBuf>>(entry["paths"].clone())? {
            ensure!(
                p.parent() == Some(root) && !p.try_exists()?,
                "Original path unavailable"
            );
            let from = dest.join(p.file_name().context("Missing name")?);
            catalog::ordinary(&from, from.is_dir())?;
            pending.push((from, p));
        }
    }
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let mut moved = vec![];
    let result = (|| -> Result<()> {
        for entry in entries {
            let id = s(&entry, "id");
            let before = s(&entry, "before");
            ensure!(
                tx.execute(
                    "UPDATE history SET body=?1 WHERE id=?2 AND body=?3",
                    rusqlite::params![before, id, s(&entry, "after")]
                )? == 1,
                "Record changed"
            );
        }
        for (from, to) in pending {
            move_new(&from, &to)?;
            moved.push((from, to));
        }
        for entry in serde_json::from_str::<Vec<Value>>(&raw)? {
            let id = s(&entry, "id");
            tx.execute("DELETE FROM objects WHERE job=?1", [&id])?;
            reuse::index(&tx, &id, &serde_json::from_str(&s(&entry, "before"))?)?;
        }
        tx.execute(
            "UPDATE repairs SET state='undone',steps='[]' WHERE id=?1",
            [key],
        )?;
        tx.commit()?;
        Ok(())
    })();
    if let Err(e) = result {
        for (from, to) in moved.into_iter().rev() {
            move_new(&to, &from)?
        }
        return Err(e);
    }
    Ok(())
}
