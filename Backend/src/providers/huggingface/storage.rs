use super::*;

pub(super) fn regular(path: &Path, dir: bool) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(m) => {
            ensure!(
                m.file_attributes() & 0x400 == 0 && if dir { m.is_dir() } else { m.is_file() },
                "Unsafe Hub path"
            );
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}
pub(super) fn child(root: &Path, name: &str, create: bool) -> Result<PathBuf> {
    ensure!(relative(name), "Unsafe file path");
    let mut out = root.to_path_buf();
    let mut parts = name.split('/').peekable();
    while let Some(part) = parts.next() {
        out.push(part);
        if parts.peek().is_some() && !regular(&out, true)? {
            if create {
                fs::create_dir(&out)?;
            } else {
                continue;
            }
            ensure!(regular(&out, true)?, "Missing directory");
        }
    }
    regular(&out, false)?;
    Ok(out)
}
pub(super) fn root(j: &Job, spec: &Spec, create: bool) -> Result<PathBuf> {
    spec.validate()?;
    ensure!(
        hex(&spec.revision, 40),
        "Pin the revision before downloading"
    );
    let mut base = PathBuf::from(&j.dir);
    ensure!(
        base.is_absolute()
            && !base
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir)),
        "Invalid destination"
    );
    for p in base.ancestors() {
        regular(p, true)?;
    }
    if create && !spec.import {
        prepare_destination(&j.dir)?;
    }
    if spec.import {
        ensure!(regular(&base, true)?, "Missing import folder");
        return Ok(base);
    }
    let prefix = if spec.folder.is_empty() {
        format!("{}/{}", spec.kind, spec.repo)
    } else {
        spec.folder.clone()
    };
    for part in prefix.split('/').chain([spec.revision.as_str()]) {
        ensure!(component(part), "Invalid folder");
        base.push(part);
        if !regular(&base, true)? && create {
            fs::create_dir(&base)?;
            ensure!(regular(&base, true)?, "Missing directory");
        }
    }
    Ok(base)
}
pub(super) fn partial(j: &Job, file: &str) -> String {
    format!(
        ".codera-{}.part",
        hex_digest(Sha256::digest(format!("{}:{file}", j.id).as_bytes()))
    )
}
pub(super) fn checked(path: &Path, a: &Asset) -> Result<String> {
    ensure!(
        regular(path, false)? && path.metadata()?.len() == a.size,
        "Invalid file size: {}",
        a.name
    );
    let mut sha = Sha256::new();
    let mut git = sha1::Sha1::new();
    let blob = a.digest.starts_with("git:");
    if blob {
        git.update(format!("blob {}\0", a.size));
    }
    let mut f = fs::File::open(path)?;
    let mut buf = vec![0; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
        if blob {
            git.update(&buf[..n]);
        }
    }
    let result = hex_digest(sha.finalize());
    let expected = if blob {
        format!("git:{}", hex_digest(git.finalize()))
    } else {
        format!("sha256:{result}")
    };
    ensure!(
        expected.eq_ignore_ascii_case(&a.digest),
        "Integrity check failed: {}",
        a.name
    );
    Ok(result)
}
pub(super) fn zip(
    root: &Path,
    j: &Job,
    hashes: &BTreeMap<String, String>,
) -> Result<(String, String)> {
    let name = format!("snapshot-{}.zip", j.id);
    let out = child(root, &name, false)?;
    let tmp = child(root, &partial(j, "/archive"), false)?;
    ensure!(!out.exists(), "Archive already exists");
    if tmp.exists() {
        fs::remove_file(&tmp)?;
    }
    let _guard = archives::PartialArchive(tmp.clone());
    let mut z = zip::ZipWriter::new(std::io::BufWriter::new(fs::File::create_new(&tmp)?));
    for key in hashes.keys() {
        let mut src = fs::File::open(child(root, key, false)?)?;
        let len = src.metadata()?.len();
        let store = archives::store_file(key, &mut src, len)?;
        let method = if store {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        z.start_file(
            key,
            zip::write::SimpleFileOptions::default()
                .large_file(needs_zip64(len, store))
                .compression_method(method),
        )?;
        std::io::copy(&mut src, &mut z)?;
    }
    let mut file = z.finish()?;
    file.flush()?;
    file.get_ref().sync_all()?;
    drop(file);
    let mut archive = zip::ZipArchive::new(fs::File::open(&tmp)?)?;
    for (key, digest) in hashes {
        ensure!(
            hash(archive.by_name(key)?)?.1 == *digest,
            "Archive verification failed"
        );
    }
    drop(archive);
    let digest = hash(fs::File::open(&tmp)?)?.1;
    fs::rename(tmp, out)?;
    Ok((name, digest))
}
pub(crate) fn verify_row(row: &Value) -> Result<()> {
    let j: Job = serde_json::from_value(row["job"].clone())?;
    let spec = j.hub.as_ref().context("Missing provider")?;
    let dir = root(&j, spec, false)?;
    let files: BTreeMap<String, String> =
        serde_json::from_value(row["result"]["hashes"].clone())
            .context("Re-analyze this legacy download to verify it")?;
    ensure!(!files.is_empty(), "No verified files");
    for (name, digest) in files {
        ensure!(
            hash(fs::File::open(child(&dir, &name, false)?)?)?.1 == digest,
            "Changed file: {name}"
        );
    }
    Ok(())
}
pub(crate) fn remove(db: &rusqlite::Connection, row: &Value) -> Result<bool> {
    let j: Job = serde_json::from_value(row["job"].clone())?;
    let spec = j.hub.as_ref().context("Missing provider")?;
    ensure!(row["legacy"] != true, "Unverified legacy files protected");
    let dir = root(&j, spec, false)?;
    ensure!(json!(dir) == row["root"], "Unexpected Hub folder");
    if !dir.exists() {
        return Ok(false);
    }
    let mut paths = vec![];
    let mut retained = false;
    let mut refs = HashSet::new();
    let mut stmt = db.prepare(
        "SELECT body FROM history WHERE id<>? AND json_extract(body,'$.root')=? COLLATE NOCASE",
    )?;
    for r in stmt.query_map(rusqlite::params![&j.id, s(row, "root")], |r| {
        r.get::<_, String>(0)
    })? {
        let other: Value = serde_json::from_str(&r?)?;
        for map in [&other["result"]["hashes"], &other["owned"]] {
            if let Some(obj) = map.as_object() {
                refs.extend(obj.keys().map(|x| x.to_lowercase()));
            }
        }
    }
    let owned: BTreeMap<String, String> = serde_json::from_value(row["owned"].clone())?;
    for (name, digest) in &owned {
        let path = child(&dir, name, false)?;
        if refs.contains(&name.to_lowercase()) {
            retained = true;
            continue;
        }
        if path.exists() {
            ensure!(
                &hash(fs::File::open(&path)?)?.1 == digest,
                "Modified file protected: {name}"
            );
            paths.push(path);
        }
    }
    for a in j.r.files.iter().filter(|a| a.selected) {
        if !owned.contains_key(&a.name) && child(&dir, &a.name, false)?.exists() {
            retained = true;
        }
    }
    if !spec.import {
        for name in
            j.r.files
                .iter()
                .filter(|a| a.selected)
                .map(|a| a.name.as_str())
                .chain(["/archive"])
        {
            let tmp = child(&dir, &partial(&j, name), false)?;
            if tmp.exists() {
                paths.push(tmp)
            }
        }
    }
    for p in paths {
        if regular(&p, false)? {
            fs::remove_file(&p)?;
        }
        if !spec.import {
            for parent in p.ancestors().skip(1).take_while(|p| *p != dir) {
                if fs::remove_dir(parent).is_err() {
                    break;
                }
            }
        }
    }
    if !spec.import && row["created"] == true {
        let _ = fs::remove_dir(dir);
    }
    Ok(retained)
}
