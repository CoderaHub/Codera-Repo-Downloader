//! Each section has a separate undo stack. A batch marker lives on the row it
//! hides, so deleting a physical release or replacing a retried job cannot
//! resurrect obsolete data. No file operations run during cleanup or undo.
use crate::{database, maintenance, removal};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    Library,
    History,
}

impl Scope {
    fn fields(self) -> (&'static str, &'static str) {
        match self {
            Self::Library => ("$.hiddenLibrary", "$.libraryBatch"),
            Self::History => ("$.hiddenHistory", "$.historyBatch"),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct Selection {
    id: String,
    time: u64,
    state: String,
}

fn change(
    db: &mut Connection,
    scope: Scope,
    records: &[Selection],
    undo: Option<i64>,
) -> Result<usize> {
    let (flag, batch) = scope.fields();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let last: i64 = tx.query_row(
        "SELECT coalesce(max(json_extract(body,?1)),0) FROM history",
        [batch],
        |row| row.get(0),
    )?;
    let changed = if let Some(target) = undo {
        // A delayed second click must never undo a different operation.
        ensure!(last == target && target > 0, "Undo is no longer available");
        tx.execute(
            "UPDATE history SET body=json_remove(body,?1,?2)
             WHERE json_extract(body,?1)=1 AND json_extract(body,?2)=?3",
            params![flag, batch, target],
        )?
    } else {
        ensure!(!records.is_empty(), "No records selected");
        let selected = serde_json::to_string(records)?;
        let pending: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='pending')",
            [],
            |row| row.get(0),
        )?;
        if pending {
            let queued: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM pending p,json_each(p.body,'$.queue') q
                  WHERE json_extract(q.value,'$.id') IN
                    (SELECT json_extract(value,'$.id') FROM json_each(?1)))",
                [&selected],
                |row| row.get(0),
            )?;
            ensure!(!queued, "A selected download is queued");
        }
        // Match the exact selection shown in the confirmation dialog, including
        // its state. A download that finished in the meantime stays untouched.
        let updated = tx.execute(
            "UPDATE history AS h SET body=json_set(h.body,?1,json('true'),?2,?3)
             FROM json_each(?4) AS item
             WHERE h.id=json_extract(item.value,'$.id')
               AND json_extract(h.body,'$.time')=json_extract(item.value,'$.time')
               AND json_extract(h.body,'$.state')=json_extract(item.value,'$.state')
               AND (?5 OR json_extract(h.body,'$.state')='done')
               AND coalesce(json_extract(h.body,?1),0)=0",
            params![
                flag,
                batch,
                last.checked_add(1).context("Too many cleanup operations")?,
                selected,
                matches!(scope, Scope::History)
            ],
        )?;
        ensure!(updated == records.len(), "Selection changed. Refresh and try again.");
        updated
    };
    tx.commit()?;
    Ok(changed)
}

#[tauri::command]
pub async fn catalog_change(
    app: tauri::AppHandle,
    scope: Scope,
    records: Vec<Selection>,
    undo: Option<i64>,
) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<_> {
        let _guards = records
            .iter()
            .map(|r| removal::Guard::acquire(&app, &r.id))
            .collect::<Result<Vec<_>>>()?;
        change(&mut database(&app)?, scope, &records, undo)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Reindexing a known path must verify its contents before restoring it, and
/// must never bring it back into History if only Library was requested.
fn restore_import(app: &tauri::AppHandle, row: &Value) -> Result<bool> {
    if row["hiddenLibrary"] != true || row["state"] != "done" {
        return Ok(false);
    }
    let id = row["job"]["id"].as_str().context("Missing job identifier")?;
    let _guard = removal::Guard::acquire(app, id)?;
    maintenance::verify_row(row)?;
    let changed = database(app)?.execute(
        "UPDATE history SET body=json_remove(body,'$.hiddenLibrary','$.libraryBatch')
         WHERE id=?1 AND json_extract(body,'$.result.path')=?2
           AND json_extract(body,'$.libraryBatch')=?3",
        params![id, row["result"]["path"].as_str(), row["libraryBatch"].as_i64()],
    )?;
    Ok(changed == 1)
}


use crate::{archives, audit_zip, hash, history, inventory, official, repository, save, Job, Url};
use serde_json::json;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::Read,
    os::windows::fs::MetadataExt,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

type Files = BTreeMap<String, String>;
const MANIFEST: &str = "Manifest.json";
const MAX_MANIFEST: u64 = 8 * 1024 * 1024;

pub(super) fn ordinary(path: &Path, directory: bool) -> Result<()> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.file_attributes() & 0x400 == 0
            && if directory { meta.is_dir() } else { meta.is_file() },
        "Unexpected file type or Windows reparse point"
    );
    Ok(())
}

fn read_manifest(source: impl Read) -> Result<String> {
    let mut text = String::new();
    source.take(MAX_MANIFEST + 1).read_to_string(&mut text)?;
    ensure!(text.len() as u64 <= MAX_MANIFEST, "Oversized manifest");
    Ok(text)
}

#[derive(Deserialize)]
struct Manifest {
    job: Job,
    hashes: Files,
    count: usize,
    bytes: u64,
    repository: Option<String>,
}

impl Manifest {
    fn parse(text: &str) -> Result<Option<Self>> {
        if text.is_empty() {
            return Ok(None);
        }
        let value: Value = serde_json::from_str(text)?;
        if value.get("job").is_none() {
            // A project report also has a Manifest.json but is not a release.
            return Ok(None);
        }
        let m: Self = serde_json::from_value(value)?;
        let job = &m.job;
        ensure!(
            repository(&job.repo)? == job.repo
                && m.repository.as_ref().is_none_or(|repo| repo.eq_ignore_ascii_case(&job.repo))
                && !job.r.tag.is_empty(),
            "Invalid repository or tag"
        );
        ensure!(
            m.count > 0 && m.count == job.r.files.iter().filter(|f| f.selected).count()
                && m.bytes > 0,
            "Invalid file totals"
        );
        let mut names = HashSet::new();
        for (key, digest) in &m.hashes {
            // Only bare filenames are eligible for the flat-layout joins below.
            ensure!(
                !key.contains(['/', '\\', ':']) && !key.ends_with(['.', ' '])
                    && !key.is_empty() && !key.chars().any(char::is_control)
                    && names.insert(key.to_lowercase())
                    && digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit()),
                "Invalid file inventory"
            );
        }
        for file in job.r.files.iter().filter(|f| f.selected) {
            let digest = m.hashes.get(&file.name).context("Selected file is missing")?;
            ensure!(official(&Url::parse(&file.url)?), "Unsupported download URL");
            if !file.digest.is_empty() {
                ensure!(file.digest.eq_ignore_ascii_case(&format!("sha256:{digest}")), "Digest mismatch");
            }
        }
        Ok(Some(m))
    }

    fn check(&self, actual: &Files, manifest: &str) -> Result<()> {
        ensure!(
            self.hashes.iter().all(|(key, digest)| actual.get(key) == Some(digest))
                && actual.get(MANIFEST) == Some(&hash(manifest.as_bytes())?.1)
                && actual.keys().all(|key| self.hashes.contains_key(key)
                    || key == MANIFEST || (self.job.links && key == "Release-Page.url")),
            "Archive changed or contains unexpected files"
        );
        Ok(())
    }
}

// A flat release owns only the prefixed entries listed by its own manifest.
// Never index an entire shared project directory as one disposable release.
fn flat_files(root: &Path, prefix: &str, manifest: &Manifest) -> Result<Files> {
    let mut files = Files::new();
    let mut add = |key: &str| -> Result<()> {
        let path = root.join(format!("{prefix}{key}"));
        ordinary(&path, false)?;
        files.insert(key.into(), hash(fs::File::open(path)?)?.1);
        Ok(())
    };
    for key in manifest.hashes.keys() {
        add(key)?;
    }
    add(MANIFEST)?;
    if manifest.job.links && root.join(format!("{prefix}Release-Page.url")).try_exists()? {
        add("Release-Page.url")?;
    }
    Ok(files)
}

pub(super) fn zip_manifest(reader: impl Read + std::io::Seek) -> Result<Option<String>> {
    let mut zip = zip::ZipArchive::new(reader)?;
    let mut manifest = None;
    for entry in zip.file_names() {
        let name = entry?;
        if name == MANIFEST || name.ends_with("/Manifest.json") || name.ends_with("\\Manifest.json") {
            manifest = Some(name.into_owned());
            break;
        }
    }
    let Some(name) = manifest else { return Ok(None) };
    let file = zip.by_name(&name)?;
    ensure!(file.is_file() && file.size() <= MAX_MANIFEST, "Invalid archived manifest");
    Ok(Some(read_manifest(file)?))
}

fn import_release(root: &Path, path: &Path) -> Result<Option<Value>> {
    let name = path.file_name().and_then(|n| n.to_str()).context("Invalid filename")?;
    let directory = path.symlink_metadata()?.is_dir();
    ordinary(path, directory)?;
    let flat = name.strip_suffix(" - Manifest.json").filter(|s| !s.is_empty() && !directory);
    let mut cached = None;
    let portable=directory && !path.join(MANIFEST).try_exists()? && path.join("Release.crdb").try_exists()?;
    let text = if portable { crate::crdb::manifest(&path.join("Release.crdb"))? } else if directory || flat.is_some() {
        let source = if directory { path.join(MANIFEST) } else { path.to_owned() };
        if !source.try_exists()? {
            return Ok(None);
        }
        ordinary(&source, false)?;
        read_manifest(fs::File::open(source)?)?
    } else if name.to_ascii_lowercase().ends_with(".zip") {
        let Some(text) = zip_manifest(fs::File::open(path)?)? else {
            return Ok(None);
        };
        text
    } else if [".7z", ".tar.gz", ".tar.xz"].iter().any(|ext| name.ends_with(ext)) {
        let (map, text) = archives::read(path)?;
        cached = Some(map);
        text
    } else {
        return Ok(None);
    };
    let Some(mut manifest) = Manifest::parse(&text)? else {
        return Ok(None);
    };
    let mut files = if let Some(label) = flat {
        flat_files(root, &format!("{label} - "), &manifest)?
    } else if let Some(map) = cached {
        map
    } else if directory {
        for child in fs::read_dir(path)? {
            ordinary(&child?.path(), false)?;
        }
        inventory(path)?
    } else {
        audit_zip(path)?
    };
    if portable {
        let mut checked=files.clone();
        ensure!(checked.remove("Release.crdb").is_some(),"Missing database");
        checked.insert(MANIFEST.into(),hash(text.as_bytes())?.1);
        manifest.check(&checked,&text)?;
    } else {manifest.check(&files, &text)?;}
    if let Some(label) = flat {
        files = files.into_iter().map(|(k, v)| (format!("{label} - {k}"), v)).collect();
    }
    // Persist a newly typed job only. Old identifiers, flags and any unknown
    // fields in external manifests must not control existing local records.
    let job = &mut manifest.job;
    job.id = Uuid::new_v4().to_string();
    job.batch = Uuid::new_v4().to_string();
    job.dir = root.to_string_lossy().into_owned();
    let output = if flat.is_some() { root } else { path };
    Ok(Some(json!({
        "job": job, "root":root, "state":"done",
        "result":{"path":output, "hashes":files, "flat":flat.is_some(),
            "bytes":manifest.bytes, "count":manifest.count},
        "time":SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()
    })))
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").to_lowercase()
}

fn scan(app: &tauri::AppHandle, root: &Path) -> Result<usize> {
    static IMPORT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _lock = IMPORT.try_lock().map_err(|_| anyhow::anyhow!("An import is running"))?;
    ensure!(root.is_absolute(), "Choose an absolute project folder");
    ordinary(root, true)?;
    let previous = history(app.clone()).map_err(anyhow::Error::msg)?;
    let mut known = HashMap::new();
    let mut occupied = HashSet::new();
    let mut count = 0;
    let mut failures = Vec::new();
    let key = path_key(root);
    for row in &previous {
        if row["root"].as_str().is_none_or(|p| path_key(Path::new(p)) != key) {
            continue;
        }
        if row["state"] != "done" {
            if let Some(folder) = row["folder"].as_str() {
                occupied.insert(path_key(Path::new(folder)));
            }
            continue;
        }
        if row["result"]["flat"] == true {
            if let Some(map) = row["result"]["hashes"].as_object() {
                occupied.extend(map.keys().map(|k| path_key(&Path::new(row["result"]["path"].as_str().unwrap_or_default()).join(k))));
            }
            match restore_import(app, row) {
                Ok(added) => count += usize::from(added),
                Err(e) => failures.push(e.to_string()),
            }
        } else if let Some(path) = row["result"]["path"].as_str() {
            known.insert(path_key(Path::new(path)), row);
        }
    }
    let mut paths = fs::read_dir(root)?
        .map(|entry| entry.map(|f| f.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    let nested = root.join("Releases");
    if nested.try_exists()? {
        ordinary(&nested, true)?;
        paths.retain(|p| p != &nested);
        for entry in fs::read_dir(&nested)? {
            let p = entry?.path();
            paths.push(p);
        }
    }
    // Discover flat manifests before their assets, which may themselves be archives.
    paths.sort_by_key(|p| !p.as_os_str().to_string_lossy().ends_with(" - Manifest.json"));
    for path in paths {
        let key = path_key(&path);
        if occupied.contains(&key) {
            continue;
        }
        let result = (|| -> Result<bool> {
            if let Some(row) = known.get(&key) {
                ordinary(&path, path.is_dir())?;
                return restore_import(app, row);
            }
            let parent=path.parent().context("Missing folder")?;
            let Some(mut row) = import_release(parent, &path)? else {
                return Ok(false);
            };
            row["root"]=serde_json::json!(root);
            row["job"]["dir"]=serde_json::json!(root);
            let id = row["job"]["id"].as_str().context("Missing identifier")?;
            if row["result"]["flat"] == true {
                if let Some(map) = row["result"]["hashes"].as_object() {
                    occupied.extend(map.keys().map(|k| path_key(&parent.join(k))));
                }
            }
            save(app, id, &row)?;
            Ok(true)
        })();
        match result {
            Ok(added) => count += usize::from(added),
            Err(e) => failures.push(format!("{} · {e}", path.display())),
        }
    }
    if let Some(error) = failures.first() {
        anyhow::bail!("Imported {count} · Failed {} · {error}", failures.len());
    }
    Ok(count)
}

pub async fn reindex(app: tauri::AppHandle, root: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || scan(&app, Path::new(&root)))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str) -> Selection {
        Selection { id: id.into(), time: 2, state: "done".into() }
    }

    fn db() -> Result<Connection> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(
            r#"CREATE TABLE history(id TEXT PRIMARY KEY, body TEXT NOT NULL);
               INSERT INTO history VALUES
               ('a','{"time":2,"state":"done","job":{"repo":"A/B"}}'),
               ('b','{"time":2,"state":"done"}'),
               ('c','{"time":2,"state":"failed"}');"#,
        )?;
        Ok(db)
    }

    #[test]
    fn cleanup_scopes_and_undo_batches_are_independent() -> Result<()> {
        let mut db = db()?;
        assert_eq!(change(&mut db, Scope::Library, &[record("a")], None)?, 1);
        assert_eq!(change(&mut db, Scope::Library, &[record("b")], None)?, 1);
        assert_eq!(change(&mut db, Scope::History, &[record("a"), record("b")], None)?, 2);
        assert!(change(&mut db, Scope::Library, &[], Some(1)).is_err());
        assert_eq!(change(&mut db, Scope::Library, &[], Some(2))?, 1);
        let saved: String = db.query_row("SELECT body FROM history WHERE id='a'", [], |r| r.get(0))?;
        let data: Value = serde_json::from_str(&saved)?;
        assert_eq!(data["hiddenLibrary"], true);
        assert_eq!(data["hiddenHistory"], true);
        assert_eq!(data["job"]["repo"], "A/B");
        assert_eq!(change(&mut db, Scope::History, &[], Some(1))?, 2);
        assert_eq!(change(&mut db, Scope::Library, &[], Some(1))?, 1);
        assert!(change(&mut db, Scope::Library, &[], Some(1)).is_err());
        Ok(())
    }

    #[test]
    fn stale_or_queued_selection_rolls_back_every_row() -> Result<()> {
        let mut db = db()?;
        assert!(change(&mut db, Scope::Library, &[record("a"), record("c")], None).is_err());
        db.execute_batch(
            r#"CREATE TABLE pending(id INTEGER PRIMARY KEY, body TEXT);
               INSERT INTO pending VALUES(1,'{"queue":[{"id":"b"}]}');"#,
        )?;
        assert!(change(&mut db, Scope::History, &[record("a"), record("b")], None).is_err());
        assert_eq!(change(&mut db, Scope::History, &[record("a")], None)?, 1);
        assert_eq!(change(&mut db, Scope::Library, &[record("a")], None)?, 1);
        db.execute("DELETE FROM history WHERE id='a'", [])?;
        assert!(change(&mut db, Scope::History, &[], Some(1)).is_err());
        Ok(())
    }

    fn metadata() -> Result<Value> {
        let digest = hash(&b"hello"[..])?.1;
        Ok(json!({
            "bytes":5, "count":1, "repository":"owner/repo",
            "hashes":{"asset.txt":digest}, "hiddenLibrary":true, "historyBatch":4,
            "job":{
                "id":"old","batch":"old","dir":"","repo":"owner/repo","name":"test",
                "engine":"none","home":"","branch":"main","speed":0,"parallel":1,
                "docs":true,"links":false,"ar":false,"hiddenHistory":true,
                "r":{"tag":"v1","date":"","pre":false,"latest":true,"body":"",
                    "files":[{"name":"asset.txt","size":5,"source":false,"digest":"",
                        "url":"https://github.com/owner/repo/releases/download/v1/asset.txt",
                        "selected":true}]}
            }
        }))
    }

    #[test]
    fn portable_five_files() -> Result<()> {
        let root=crate::new_dir(&std::env::temp_dir(),"portable-five")?;
        let folder=crate::new_dir(&root,"v1")?;
        let mut v=metadata()?;
        v["job"]["links"]=json!(true);
        v["job"]["r"]["files"][0]["name"]=json!("Source.zip");
        v["job"]["r"]["files"][0]["source"]=json!(true);
        v["hashes"]=json!({});
        for key in ["Source.zip","Release.html","RELEASE-v1.md","Release-Page.url"] {
          fs::write(folder.join(key),"hello")?;
          if key!="Release-Page.url"{v["hashes"][key]=json!(hash(&b"hello"[..])?.1);}
        }
        crate::crdb::release(&folder,"owner/repo","v1",&v.to_string())?;
        assert_eq!(fs::read_dir(&folder)?.count(),5);
        let row=import_release(&root,&folder)?.unwrap();
        maintenance::verify_row(&row)?;
        fs::write(folder.join("Source.zip"),"changed")?;
        assert!(import_release(&root,&folder).is_err());
        fs::remove_dir_all(root)?;Ok(())
    }

    #[test]
    fn imported_manifest_rejects_unrelated_files_and_unsafe_names() -> Result<()> {
        let mut data = metadata()?;
        let text = data.to_string();
        let manifest = Manifest::parse(&text)?.unwrap();
        let mut map = manifest.hashes.clone();
        map.insert(MANIFEST.into(), hash(text.as_bytes())?.1);
        manifest.check(&map, &text)?;
        map.insert("unrelated".into(), hash(&b"mine"[..])?.1);
        assert!(manifest.check(&map, &text).is_err());
        data["hashes"]["../outside"] = data["hashes"]["asset.txt"].clone();
        assert!(Manifest::parse(&data.to_string()).is_err());
        assert!(Manifest::parse(r#"{"schema":1,"releases":[]}"#)?.is_none());
        Ok(())
    }

    #[test]
    fn folder_and_flat_import_validate_files_and_drop_old_flags() -> Result<()> {
        let root = crate::new_dir(&std::env::temp_dir(), "catalog-import")?;
        let folder = crate::new_dir(&root, "v1")?;
        let text = metadata()?.to_string();
        let manifest = folder.join(MANIFEST);
        fs::write(&manifest, &text)?;
        fs::write(folder.join("asset.txt"), "hello")?;
        let row = import_release(&root, &folder)?.unwrap();
        assert_ne!(row["job"]["id"], "old");
        assert!(row.get("hiddenLibrary").is_none() && row["job"].get("hiddenHistory").is_none());
        assert!(row.get("historyBatch").is_none());
        maintenance::verify_row(&row)?;
        let flat = root.join("v1 - Manifest.json");
        let asset = root.join("v1 - asset.txt");
        fs::rename(manifest, &flat)?;
        fs::rename(folder.join("asset.txt"), &asset)?;
        fs::remove_dir(folder)?;
        let row = import_release(&root, &flat)?.unwrap();
        assert_eq!(row["result"]["flat"], true);
        maintenance::verify_row(&row)?;
        fs::write(&asset, "changed")?;
        assert!(import_release(&root, &flat).is_err());
        fs::remove_file(asset)?;
        fs::remove_file(flat)?;
        fs::remove_dir(root)?;
        Ok(())
    }

    #[test]
    fn zip_import_requires_a_real_manifest() -> Result<()> {
        use std::io::{Cursor, Write};
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        archive.start_file("v1/Manifest.json", options)?;
        let text = metadata()?.to_string();
        archive.write_all(text.as_bytes())?;
        assert_eq!(zip_manifest(archive.finish()?)?, Some(text));
        assert!(zip_manifest(Cursor::new(b"invalid zip")).is_err());
        Ok(())
    }
}
