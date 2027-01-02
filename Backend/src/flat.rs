use super::*;
use std::collections::BTreeMap;
type Files = BTreeMap<String, String>;

// Stage inside the release folder, then publish without replacing any existing file.
pub fn publish(folder: &Path, hashes: &Files) -> Result<Files> {
    ensure!(inventory(folder)? == *hashes, "Release changed");
    let root = folder.parent().context("No project folder")?;
    let label = folder
        .file_name()
        .context("No release name")?
        .to_string_lossy();
    let mut files = Files::new();
    for i in 0..10000 {
        let prefix = if i == 0 {
            format!("{label} - ")
        } else {
            format!("{label} ({i}) - ")
        };
        if hashes.keys().any(|k| {
            root.join(format!("{prefix}{k}"))
                .try_exists()
                .unwrap_or(true)
        }) {
            continue;
        }
        let mut created = Vec::new();
        let result: Result<()> = (|| {
            for (key, digest) in hashes {
                let name = format!("{prefix}{key}");
                let target = root.join(&name);
                let mut out = fs::File::create_new(&target)?;
                created.push(target.clone());
                std::io::copy(&mut fs::File::open(folder.join(key))?, &mut out)?;
                out.sync_all()?;
                drop(out);
                ensure!(
                    hash(fs::File::open(&target)?)?.1 == *digest,
                    "Copy verification failed"
                );
                files.insert(name, digest.clone());
            }
            Ok(())
        })();
        if let Err(e) = result {
            for f in created {
                let _ = fs::remove_file(f);
            }
            return Err(e);
        }
        for key in hashes.keys() {
            fs::remove_file(folder.join(key))?
        }
        fs::remove_dir(folder)?;
        return Ok(files);
    }
    bail!("No free release prefix")
}
pub fn check(row: &Value) -> Result<Vec<PathBuf>> {
    let root=PathBuf::from(s(row,"root"));
    let dir=PathBuf::from(s(&row["result"],"path"));
    ensure!(
        dir.is_absolute()
            && dir.is_dir()
            && !dir.is_symlink()
            && layout::valid_parent(&root,&dir.join("asset")),
        "Invalid project path"
    );
    let files: Files = serde_json::from_value(row["result"]["hashes"].clone())?;
    ensure!(!files.is_empty(), "Missing file list");
    let mut paths = vec![];
    for (key, d) in files {
        let p = dir.join(&key);
        ensure!(
            key.contains(" - ")
                && !key.contains(['/', '\\', ':'])
                && p.parent() == Some(dir.as_path())
                && !p.is_symlink()
                && p.is_file()
                && hash(fs::File::open(&p)?)?.1 == d,
            "Changed file: {key}"
        );
        paths.push(p);
    }
    Ok(paths)
}
#[test]
fn separate_inventories() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "flat")?;
    let mut rows = vec![];
    for _ in 0..2 {
        let folder = new_dir(&root, "demo")?;
        put(folder.join("setup.exe"), "fixture")?;
        let hashes = publish(&folder, &inventory(&folder)?)?;
        rows.push(
            json!({"root":root,"result":{"flat":true,"path":root,"hashes":hashes},"state":"done"}),
        )
    }
    removal::delete_output(&rows[0])?;
    check(&rows[1])?;
    removal::delete_output(&rows[1])?;
    fs::remove_dir(root)?;
    Ok(())
}
