//! Durable handoff between verified downloads and archive publication.
use super::*;
use std::collections::BTreeMap;
use std::os::windows::fs::MetadataExt;

type Hashes = BTreeMap<String, String>;

#[derive(Serialize, Deserialize)]
pub(super) struct Checkpoint {
    nonce: String,
    hashes: Hashes,
    bytes: u64,
    count: usize,
    kind: String,
}

fn present(path: &Path, directory: bool) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(meta) => {
            ensure!(
                meta.file_attributes() & 0x400 == 0
                    && if directory {
                        meta.is_dir()
                    } else {
                        meta.is_file()
                    },
                "Unexpected file type or Windows reparse point"
            );
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

// A crash can leave only a subset of the inputs after the final rename.
// Validate the entire remainder before removing any file. Never walk subfolders.
pub(super) fn cleanup(folder: &Path, hashes: &Hashes) -> Result<()> {
    if !present(folder, true)? {
        return Ok(());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("Invalid filename"))?;
        let path = entry.path();
        let digest = hashes
            .get(&name)
            .context("Unrelated file in release folder")?;
        ensure!(
            present(&path, false)?
                && &hash(archives::buffered(fs::File::open(&path)?))?.1 == digest,
            "Changed input retained: {name}"
        );
        paths.push(path);
    }
    for path in paths {
        if present(&path, false)? {
            fs::remove_file(path)?;
        }
    }
    fs::remove_dir(folder)?;
    Ok(())
}

impl Checkpoint {
    pub(super) fn new(hashes: Hashes, bytes: u64, count: usize, kind: &str) -> Self {
        Self {
            nonce: uuid::Uuid::new_v4().to_string(),
            hashes,
            bytes,
            count,
            kind: kind.into(),
        }
    }

    fn paths(&self, folder: &Path, engine: &str) -> Result<(PathBuf, PathBuf)> {
        let root = folder.parent().context("No project folder")?;
        let name = folder
            .file_name()
            .context("No release name")?
            .to_string_lossy();
        let nonce = uuid::Uuid::parse_str(&self.nonce)?;
        ensure!(
            nonce.to_string() == self.nonce && nonce.get_version_num() == 4,
            "Invalid archive ID"
        );
        ensure!(present(root, true)?, "Missing project folder");
        let ext = archives::extension(engine);
        Ok((
            root.join(format!("{name}.{ext}")),
            root.join(format!(".{nonce}.{ext}")),
        ))
    }

    // A stopped job may own both a workspace and an unpublished archive,
    // or a verified archive after a crash between rename and history save.
    pub(super) fn discard(&self, folder: &Path, engine: &str) -> Result<()> {
        let (target, temp) = self.paths(folder, engine)?;
        let published = present(&target, false)?;
        let staged = present(&temp, false)?;
        if published {
            ensure!(!staged && audit_zip(&target)? == self.hashes, "Archive changed");
        }
        cleanup(folder, &self.hashes)?;
        if published {
            fs::remove_file(target)?;
        } else if staged {
            fs::remove_file(temp)?;
        }
        Ok(())
    }

    pub(super) fn check_new(&self, folder: &Path, engine: &str) -> Result<()> {
        let (target, temp) = self.paths(folder, engine)?;
        ensure!(
            !present(&target, false)? && !present(&temp, false)?,
            "Archive exists"
        );
        Ok(())
    }

    fn finish(
        self,
        folder: &Path,
        engine: &str,
        eco: bool,
        flat: bool,
        resumed: bool,
    ) -> Result<Value> {
        let (target, temp) = self.paths(folder, engine)?;
        let inputs = present(folder, true)?;
        if resumed && present(&target, false)? {
            ensure!(!present(&temp, false)?, "Conflicting archive outputs");
            ensure!(
                audit_zip(&target)? == self.hashes,
                "Published archive changed"
            );
            cleanup(folder, &self.hashes)?;
        } else {
            ensure!(inputs, "Missing archive inputs");
            if resumed && present(&temp, false)? {
                // This exact private UUID was reserved in SQLite before packing.
                // No wildcard cleanup, even when other jobs share this project.
                fs::remove_file(&temp)?;
            }
            let needed = self
                .bytes
                .saturating_mul(if engine == "winrar" { 2 } else { 1 });
            ensure!(
                fs2::available_space(folder)? >= needed,
                "Insufficient space"
            );
            pack(folder, engine, eco, flat, &self.hashes, &temp)?;
        }
        Ok(
            json!({"path":target,"hashes":self.hashes,"bytes":self.bytes,"count":self.count,"kind":self.kind}),
        )
    }

    pub(super) async fn run(
        self,
        app: &tauri::AppHandle,
        j: &Job,
        folder: &Path,
        resumed: bool,
    ) -> Result<Value> {
        ensure!(
            !self.hashes.is_empty()
                && self.count == j.r.files.iter().filter(|a| a.selected).count()
                && j.r
                    .files
                    .iter()
                    .filter(|a| a.selected)
                    .all(|a| self.hashes.contains_key(&a.name))
                && self.hashes.iter().all(|(key, value)| {
                    !key.contains(['/', '\\', ':'])
                        && !matches!(key.as_str(), "" | "." | "..")
                        && value.len() == 64
                        && value.bytes().all(|b| b.is_ascii_hexdigit())
                }),
            "Invalid archive checkpoint"
        );
        let _permit = archives::compression_slot(j.eco).await?;
        ready(app, &j.id).await?;
        let (dir, engine, eco, flat) = (folder.to_path_buf(), j.engine.clone(), j.eco, j.flat);
        tokio::task::spawn_blocking(move || self.finish(&dir, &engine, eco, flat, resumed)).await?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_inputs_are_kept_even_when_compression_succeeds() -> Result<()> {
        let root = new_dir(&std::env::temp_dir(), "pack-changed")?;
        let folder = new_dir(&root, "demo")?;
        let one = folder.join("first.txt");
        let two = folder.join("second.AppImage");
        put(one.clone(), "original")?;
        put(two.clone(), "unchanged")?;
        let before = inventory(&folder)?;
        fs::write(&two, "modified")?;
        let stage = root.join(".stage.zip");
        assert!(pack(&folder, "zip", false, false, &before, &stage).is_err());
        assert!(!stage.exists() && !root.join("demo.zip").exists());
        assert!(cleanup(&folder, &before).is_err());
        assert_eq!(fs::read_to_string(&one)?, "original");
        assert_eq!(fs::read_to_string(&two)?, "modified");
        fs::remove_file(one)?;
        fs::remove_file(two)?;
        fs::remove_dir(folder)?;
        fs::remove_dir(root)?;
        Ok(())
    }

    #[test]
    fn restart_before_and_after_archive_rename() -> Result<()> {
        let root = new_dir(&std::env::temp_dir(), "pack-recovery")?;
        let folder = new_dir(&root, "demo")?;
        put(folder.join("a.txt"), "hello")?;
        put(folder.join("b.txt"), "world")?;
        let cp = Checkpoint::new(inventory(&folder)?, 10, 2, "Stable");
        let saved = serde_json::to_string(&cp)?;
        let restore = || serde_json::from_str::<Checkpoint>(&saved);
        let (target, temp) = cp.paths(&folder, "zip")?;
        cp.check_new(&folder, "zip")?;
        put(temp.clone(), "truncated archive")?;
        let other = root.join(".unrelated.zip");
        put(other.clone(), "mine")?;
        let result = restore()?.finish(&folder, "zip", false, false, true)?;
        assert_eq!(result["hashes"], json!(cp.hashes));
        assert!(!temp.exists() && !folder.exists());
        assert_eq!(fs::read_to_string(&other)?, "mine");
        fs::create_dir(&folder)?;
        put(folder.join("a.txt"), "hello")?;
        put(folder.join("unrelated.txt"), "keep")?;
        assert!(restore()?
            .finish(&folder, "zip", false, false, true)
            .is_err());
        assert!(folder.join("a.txt").exists());
        fs::remove_file(folder.join("unrelated.txt"))?;
        assert_eq!(
            restore()?.finish(&folder, "zip", false, false, true)?,
            result
        );
        assert!(!folder.exists());
        assert_eq!(
            restore()?.finish(&folder, "zip", false, false, true)?,
            result
        );
        fs::write(&target, b"changed")?;
        assert!(restore()?
            .finish(&folder, "zip", false, false, true)
            .is_err());
        assert_eq!(fs::read(&target)?, b"changed");
        fs::remove_file(target)?;
        fs::remove_file(other)?;
        fs::remove_dir(root)?;
        Ok(())
    }
}
