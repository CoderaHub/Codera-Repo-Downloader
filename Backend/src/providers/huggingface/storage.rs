use super::*;

pub(super) const REVISION_MARKER: &str = ".codera-revision.json";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlannedPath {
    pub(super) path: String,
    pub(super) folder: String,
    pub(super) collision: bool,
    pub(super) cli_allowed: bool,
    pub(super) cli_reason: Option<String>,
}

pub(super) fn sanitize_ref(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || hex(trimmed, 40) {
        return String::new();
    }
    let mut out = String::with_capacity(trimmed.len().min(64));
    let mut last_under = false;
    for ch in trimmed.chars() {
        if out.len() >= 64 {
            break;
        }
        let mapped = if ch.is_control()
            || ch.is_whitespace()
            || r#"<>:"/\|?*"#.contains(ch)
        {
            '_'
        } else {
            ch
        };
        if mapped == '_' {
            if !last_under {
                out.push('_');
                last_under = true;
            }
        } else {
            out.push(mapped);
            last_under = false;
        }
    }
    let clean = out.trim_matches(['.', ' ', '_', '-']).to_owned();
    if clean.is_empty() {
        return String::new();
    }
    let stem = clean
        .split('.')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON"
            | "NUL"
            | "AUX"
            | "PRN"
            | "CONIN$"
            | "CONOUT$"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if reserved {
        format!("_{clean}")
    } else {
        clean
    }
}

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

pub(super) fn identify_existing_revision(
    dir: &Path,
    db: Option<&rusqlite::Connection>,
    kind: &str,
    repo: &str,
) -> Result<Option<String>> {
    if !regular(dir, true)? {
        return Ok(None);
    }
    if let Some(leaf) = dir.file_name().and_then(|n| n.to_str()) {
        if hex(leaf, 40) {
            return Ok(Some(leaf.to_ascii_lowercase()));
        }
    }
    let marker = dir.join(REVISION_MARKER);
    if regular(&marker, false)? {
        if let Ok(text) = fs::read_to_string(&marker) {
            if let Ok(val) = serde_json::from_str::<Value>(&text) {
                let rev = s(&val, "revision");
                if hex(&rev, 40)
                    && s(&val, "kind").eq_ignore_ascii_case(kind)
                    && s(&val, "repo").eq_ignore_ascii_case(repo)
                {
                    return Ok(Some(rev.to_ascii_lowercase()));
                }
            }
        }
    }
    if let Some(conn) = db {
        let dir_str = dir.to_string_lossy().into_owned();
        if let Ok(mut stmt) = conn.prepare(
            "SELECT body FROM history WHERE json_extract(body,'$.root')=?1 COLLATE NOCASE LIMIT 5",
        ) {
            if let Ok(rows) = stmt.query_map([dir_str], |r| r.get::<_, String>(0)) {
                for row in rows.flatten() {
                    if let Ok(val) = serde_json::from_str::<Value>(&row) {
                        let rev = s(&val["job"]["hub"], "revision");
                        if hex(&rev, 40)
                            && s(&val["job"]["hub"], "kind").eq_ignore_ascii_case(kind)
                            && s(&val["job"]["hub"], "repo").eq_ignore_ascii_case(repo)
                        {
                            return Ok(Some(rev.to_ascii_lowercase()));
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

pub(super) fn write_marker(dir: &Path, spec: &Spec) -> Result<()> {
    let marker = dir.join(REVISION_MARKER);
    if regular(&marker, false)? {
        return Ok(());
    }
    let body = json!({
        "kind": spec.kind,
        "repo": spec.repo,
        "revision": spec.revision.to_ascii_lowercase(),
        "revisionRef": spec.revision_ref,
    });
    fs::File::create_new(&marker)?.write_all(body.to_string().as_bytes())?;
    Ok(())
}

fn validate_base(dir: &str) -> Result<PathBuf> {
    let base = PathBuf::from(dir);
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
    Ok(base)
}

fn candidate_folders(spec: &Spec) -> Vec<String> {
    let sha = spec.revision.to_ascii_lowercase();
    let mode = spec.revision_mode.as_str();
    match mode {
        "short" => [12usize, 16, 20, 24, 32, 40]
            .into_iter()
            .map(|len| sha[..len].to_owned())
            .collect(),
        "ref_short" => {
            let safe_ref = sanitize_ref(&spec.revision_ref);
            if safe_ref.is_empty() {
                [12usize, 16, 20, 24, 32, 40]
                    .into_iter()
                    .map(|len| sha[..len].to_owned())
                    .collect()
            } else {
                let mut list: Vec<String> = [12usize, 16, 20, 24, 32, 40]
                    .into_iter()
                    .map(|len| format!("{safe_ref}-{}", &sha[..len]))
                    .filter(|c| component(c))
                    .collect();
                list.push(sha);
                list
            }
        }
        _ => vec![sha],
    }
}

/// Pure read-only destination planner used identically by preview and execution.
pub(super) fn plan_destination(
    dir: &str,
    spec: &Spec,
    db: Option<&rusqlite::Connection>,
) -> Result<PlannedPath> {
    spec.validate()?;
    ensure!(hex(&spec.revision, 40), "Pin the revision before downloading");
    let base = validate_base(dir)?;
    if spec.import {
        return Ok(PlannedPath {
            path: base.display().to_string(),
            folder: String::new(),
            collision: false,
            cli_allowed: false,
            cli_reason: Some("import".into()),
        });
    }
    let mut parent = base;
    let prefix = if spec.folder.is_empty() {
        format!("{}/{}", spec.kind, spec.repo)
    } else {
        spec.folder.clone()
    };
    for part in prefix.split('/') {
        ensure!(component(part), "Invalid folder");
        parent.push(part);
        regular(&parent, true)?;
    }

    let target_sha = spec.revision.to_ascii_lowercase();
    let candidates = candidate_folders(spec);
    let mut collision = false;
    let mut chosen = None;
    for (idx, cand) in candidates.iter().enumerate() {
        ensure!(component(cand), "Invalid folder");
        let cand_path = parent.join(cand);
        if !regular(&cand_path, true)? {
            chosen = Some((cand.clone(), cand_path));
            break;
        }
        if let Some(owner) = identify_existing_revision(&cand_path, db, &spec.kind, &spec.repo)? {
            if owner == target_sha {
                chosen = Some((cand.clone(), cand_path));
                break;
            }
        }
        collision = true;
        if idx + 1 == candidates.len() {
            bail!("Revision folder collision: existing folder cannot be verified");
        }
    }
    let (folder, path) = chosen.context("No safe revision folder available")?;
    let cli_reason = if !spec.folder.is_empty() {
        Some("custom_folder".into())
    } else if !spec.repo.contains('/') {
        Some("short_repo".into())
    } else if !matches!(spec.revision_mode.as_str(), "" | "full") || folder != target_sha {
        Some("revision_mode".into())
    } else {
        None
    };
    Ok(PlannedPath {
        path: path.display().to_string(),
        folder,
        collision,
        cli_allowed: cli_reason.is_none(),
        cli_reason,
    })
}

pub(super) fn root(j: &Job, spec: &Spec, create: bool) -> Result<PathBuf> {
    spec.validate()?;
    ensure!(
        hex(&spec.revision, 40),
        "Pin the revision before downloading"
    );
    let mut base = validate_base(&j.dir)?;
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
    let leaf = if spec.resolved_folder.is_empty() {
        spec.revision.as_str()
    } else {
        spec.resolved_folder.as_str()
    };
    for part in prefix.split('/').chain([leaf]) {
        ensure!(component(part), "Invalid folder");
        base.push(part);
        if !regular(&base, true)? && create {
            fs::create_dir(&base)?;
            ensure!(regular(&base, true)?, "Missing directory");
        }
    }
    if create {
        if let Some(owner) = identify_existing_revision(&base, None, &spec.kind, &spec.repo)? {
            ensure!(
                owner.eq_ignore_ascii_case(&spec.revision),
                "Existing folder belongs to a different revision"
            );
        } else {
            let mut entries = fs::read_dir(&base)?;
            ensure!(
                entries.next().is_none(),
                "Existing folder cannot be verified; refusing to merge"
            );
        }
        write_marker(&base, spec)?;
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
    if !spec.import && row["created"] == true && refs.is_empty() {
        let marker = dir.join(REVISION_MARKER);
        let only_marker = fs::read_dir(&dir)
            .ok()
            .is_some_and(|it| {
                let names: Vec<_> = it.flatten().map(|e| e.file_name()).collect();
                names.len() == 1 && names[0].to_string_lossy() == REVISION_MARKER
            });
        if only_marker && regular(&marker, false)? {
            let _ = fs::remove_file(&marker);
        }
        let _ = fs::remove_dir(dir);
    }
    Ok(retained)
}
