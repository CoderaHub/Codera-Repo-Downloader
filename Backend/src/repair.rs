//! Local-only repair. A preview never grants authority to arbitrary frontend paths.
use super::*;
use crate::repair_progress as progress;
use rusqlite::Connection;
use std::collections::BTreeMap;
type Map = BTreeMap<String, String>;
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Step {
    from: String,
    to: String,
    body: String,
    stamp: String,
}
#[derive(Serialize, Deserialize, Clone)]
struct Request {
    root: String,
    repo: String,
    hf: bool,
    mode: String,
    template: String,
    #[serde(default)]
    force: bool,
    #[serde(default)]
    hashes: bool,
    #[serde(default)]
    archives: bool,
}
pub(super) fn walk(
    dir: &Path,
    base: &Path,
    deep: bool,
    files: &mut Map,
    warnings: &mut Vec<String>,
) -> Result<()> {
    inspect(dir, base, deep, files, warnings, None, true)
}
fn inventory(
    dir: &Path,
    base: &Path,
    items: &mut Vec<(String, u64)>,
    warnings: &mut Vec<String>,
) -> Result<()> {
    ensure!(
        dir.strip_prefix(base)?.components().count() < 64,
        "Folder nesting exceeds 64"
    );
    for entry in fs::read_dir(dir)? {
        progress::check()?;
        let p = entry?.path();
        let name = p
            .strip_prefix(base)?
            .to_str()
            .context("Unsupported filename")?
            .to_owned();
        let isdir = p.symlink_metadata()?.is_dir();
        catalog::ordinary(&p, isdir)?;
        if p.ends_with(".git") {
            warnings.push(format!("Protected: {name}"));
            continue;
        }
        if isdir {
            inventory(&p, base, items, warnings)?;
            continue;
        }
        if matches!(
            p.file_name().and_then(|n| n.to_str()),
            Some(
                "Project.crdb"
                    | "Project.crdb-journal"
                    | "Release.crdb-journal"
                    | "Project.crdb-wal"
                    | "Project.crdb-shm"
            )
        ) {
            continue;
        }
        if p.extension().is_some_and(|ext| ext == "crdb")
            && p.file_stem().and_then(|v| v.to_str()).is_some_and(|v| {
                v.strip_prefix("Recovered-")
                    .or_else(|| v.strip_prefix("Damaged-"))
                    .is_some_and(|id| uuid::Uuid::parse_str(id).is_ok())
            })
        {
            continue;
        }
        let size = p.metadata()?.len();
        if name.ends_with(".partial") {
            warnings.push(format!("Incomplete: {name}"))
        }
        progress::add(size);
        items.push((name, size));
    }
    Ok(())
}
// A standalone compressed stream (e.g. a TinyASR .tzf.gz model) is not
// necessarily a tarball. Validate it to EOF without extracting to disk.
fn check_stream(reader: impl Read) -> Result<()> {
    const LIMIT: u64 = 64 << 30;
    let mut input = progress::Reader(reader.take(LIMIT + 1), false);
    ensure!(std::io::copy(&mut input, &mut std::io::sink())? <= LIMIT, "Archive scan limit");
    Ok(())
}

fn check_archive(path: &Path, name: &str) -> Result<()> {
    if name.ends_with(".gz") && !name.ends_with(".tar.gz") {
        let src = std::io::BufReader::new(fs::File::open(path)?);
        return check_stream(flate2::bufread::MultiGzDecoder::new(src));
    }
    if name.ends_with(".xz") && !name.ends_with(".tar.xz") {
        let src = std::io::BufReader::new(fs::File::open(path)?);
        return check_stream(lzma_rust2::XzReader::new(src, true));
    }
    archives::audit(path).map(|_| ())
}

#[test]
fn standalone_gzip_checks_all_members_and_rejects_corruption() -> Result<()> {
    use std::io::Write;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(b"TZF7 model")?;
    let mut data = encoder.finish()?;
    data.extend_from_within(..);
    let verify = |data: &[u8]| check_stream(flate2::bufread::MultiGzDecoder::new(data));
    verify(&data)?;
    assert!(verify(&data[..data.len() - 1]).is_err());
    let crc = data.len() - 8;
    data[crc] ^= 1;
    assert!(verify(&data).is_err());
    Ok(())
}

pub(super) fn inspect(
    dir: &Path,
    base: &Path,
    deep: bool,
    files: &mut Map,
    warnings: &mut Vec<String>,
    cache: Option<&Connection>,
    archives_on: bool,
) -> Result<()> {
    use rusqlite::OptionalExtension;
    progress::phase("inventory")?;
    let mut items = vec![];
    inventory(dir, base, &mut items, warnings)?;
    if let Some(db) = cache {
        db.execute_batch("CREATE TABLE IF NOT EXISTS repair_cache(path TEXT PRIMARY KEY,signature TEXT,digest TEXT)")?;
    }
    let mut pending = Vec::new();
    let width = progress::width();
    let mut writes = Vec::new();
    let flush = |batch: &mut Vec<(String, String, String)>| -> Result<()> {
        if let Some(db) = cache {
            let tx = db.unchecked_transaction()?;
            {
                let mut stmt =
                    tx.prepare_cached("INSERT OR REPLACE INTO repair_cache VALUES(?1,?2,?3)")?;
                for (path, sig, digest) in batch.drain(..) {
                    stmt.execute([path, sig, digest])?;
                }
            }
            tx.commit()?;
        }
        Ok(())
    };
    let count = items.len();
    for (idx, (name, size)) in items.into_iter().enumerate() {
        progress::check()?;
        let p = base.join(&name);
        catalog::ordinary(&p, false)?;
        if !deep {
            files.insert(name, size.to_string());
            progress::finish(size, false);
            continue;
        }
        let modified = p.metadata()?.modified()?;
        let sig = format!("{modified:?}/{size}/{archives_on}");
        let hit = if let Some(db) = cache {
            db.prepare_cached("SELECT digest FROM repair_cache WHERE path=?1 AND signature=?2")?
                .query_row([p.to_string_lossy().as_ref(), &sig], |r| {
                    r.get::<_, String>(0)
                })
                .optional()?
        } else {
            None
        };
        if let Some(d) = hit {
            files.insert(name, d);
            progress::finish(size, true);
        } else {
            pending.push((name, size, p, modified, sig));
        }
        if pending.is_empty() || (idx + 1 < count && pending.len() < width) {
            continue;
        }
        let process = |(name, size, p, modified, sig): (
            String,
            u64,
            PathBuf,
            std::time::SystemTime,
            String,
        )|
         -> Result<_> {
            progress::begin(&name);
            let digest = hash(progress::Reader(fs::File::open(&p)?, true))?.1;
            let mut warnings = Vec::new();
            if archives_on && name.to_ascii_lowercase().ends_with(".zip") {
                let result = (|| -> Result<()> {
                    progress::archive();
                    let mut z = zip::ZipArchive::new(fs::File::open(&p)?)?;
                    let mut total = 0u64;
                    for i in 0..z.len() {
                        let mut entry = z.by_index(i)?;
                        total = total.saturating_add(entry.size());
                        ensure!(total <= 64u64 << 30, "Archive scan limit");
                        ensure!(entry.enclosed_name().is_some(), "Invalid path");
                        let expected = entry.size();
                        ensure!(
                            std::io::copy(
                                &mut progress::Reader(
                                    entry.by_ref().take(expected.saturating_add(1)),
                                    false
                                ),
                                &mut std::io::sink()
                            )? == expected,
                            "Invalid entry"
                        );
                    }
                    Ok(())
                })();
                if let Err(e) = result {
                    warnings.push(format!("{name}: {e}"))
                }
            } else if archives_on && archives::special(&p) {
                progress::archive();
                if check_archive(&p, &name.to_ascii_lowercase()).is_err() {
                    warnings.push(format!("Review archive: {name}"))
                }
            }
            progress::check()?;
            let after = p.metadata()?;
            ensure!(
                after.len() == size && after.modified()? == modified,
                "File changed during scan: {name}"
            );
            progress::finish(0, false);
            Ok((name, p, sig, digest, warnings))
        };
        progress::batch(pending.len());
        let results = if pending.len() == 1 {
            vec![process(pending.pop().unwrap())?]
        } else {
            std::thread::scope(|scope| -> Result<Vec<_>> {
                let jobs = pending
                    .drain(..)
                    .map(|item| scope.spawn(move || progress::worker(|| process(item))))
                    .collect::<Vec<_>>();
                jobs.into_iter()
                    .map(|job| {
                        job.join()
                            .map_err(|_| anyhow::anyhow!("Scan worker stopped"))?
                    })
                    .collect()
            })?
        };
        for (name, p, sig, digest, issues) in results {
            if cache.is_some() && issues.is_empty() {
                writes.push((p.to_string_lossy().into_owned(), sig, digest.clone()));
                if writes.len() >= 64 || size >= 8 * 1024 * 1024 {
                    flush(&mut writes)?;
                }
            }
            warnings.extend(issues);
            files.insert(name, digest);
        }
    }
    if !writes.is_empty() {
        flush(&mut writes)?;
    }
    progress::check()
}
fn fingerprint(p: &Path) -> Result<String> {
    catalog::ordinary(p, p.is_dir())?;
    if p.is_file() {
        return Ok(hash(fs::File::open(p)?)?.1);
    }
    let mut files = Map::new();
    let mut warnings = vec![];
    walk(p, p, true, &mut files, &mut warnings)?;
    ensure!(
        warnings.is_empty() && !files.is_empty(),
        "Review before moving {}",
        p.display()
    );
    Ok(hex_digest(Sha256::digest(serde_json::to_vec(&files)?)))
}
fn origin(root: &Path) -> Option<(String, bool)> {
    for name in [
        "GitHub-Repository.url",
        "HuggingFace-Repository.url",
        "Hugging-Face-Repository.url",
        ".git/config",
        "README.md",
    ] {
        let path = root.join(name);
        if name.contains('/') && catalog::ordinary(&root.join(".git"), true).is_err() {
            continue;
        }
        if catalog::ordinary(&path, false).is_err() || path.metadata().ok()?.len() > 524288 {
            continue;
        }
        let text = fs::read_to_string(path).unwrap_or_default();
        let re=regex::Regex::new(r"(?i)(?:https://|git@)(github\.com|huggingface\.co)[/:](?:(?:datasets|spaces)/)?([\w.-]+/[\w.-]+)").ok()?;
        let mut found = re.captures_iter(&text);
        if let Some(m) = found.next() {
            if name == "README.md" && found.next().is_some() {
                continue;
            }
            return Some((
                m[2].trim_end_matches(".git").into(),
                m[1].eq_ignore_ascii_case("huggingface.co"),
            ));
        }
    }
    None
}
fn tracked(db: &Connection, root: &Path) -> Result<Vec<Value>> {
    let mut q =
        db.prepare("SELECT body FROM history WHERE json_extract(body,'$.root')=?1 COLLATE NOCASE")?;
    let mut rows = q.query([root.to_string_lossy().as_ref()])?;
    let mut out = vec![];
    while let Some(row) = rows.next()? {
        out.push(serde_json::from_str(row.get_ref(0)?.as_str()?)?)
    }
    Ok(out)
}
fn plan(db: &Connection, req: &Request) -> Result<Value> {
    let root = Path::new(&req.root);
    layout::safe_root(root)?;
    let known = tracked(db, root)?;
    let mut warnings = vec![];
    let mut steps = Vec::new();
    let mut files = Map::new();
    let deep = req.mode == "deep" || (req.mode == "custom" && (req.hashes || req.archives));
    inspect(
        root,
        root,
        deep,
        &mut files,
        &mut warnings,
        if deep && !req.force { Some(db) } else { None },
        req.mode == "deep" || req.archives,
    )?;
    progress::phase("compare")?;
    let mut verified = Map::new();
    if deep {
        let legacy = root.join("Manifest.json");
        if legacy.is_file() && legacy.metadata()?.len() <= 8388608 {
            catalog::ordinary(&legacy, false)?;
            if let Ok(v) = serde_json::from_reader::<_, Value>(fs::File::open(&legacy)?) {
                if let Some(old) = v["local_sha256"].as_object() {
                    for (k, d) in old {
                        if let Some(digest) =
                            files.get(k).filter(|h| Some(h.as_str()) == d.as_str())
                        {
                            verified.insert(k.clone(), digest.clone());
                        } else {
                            warnings.push(format!("Missing or changed: {k}"));
                        }
                    }
                }
            }
        }
    }
    let detected = origin(root)
        .or_else(|| {
            let file = root.join("Manifest.json");
            catalog::ordinary(&file, false).ok()?;
            if file.metadata().ok()?.len() > 8388608 {
                return None;
            }
            let value: Value = serde_json::from_reader(fs::File::open(file).ok()?).ok()?;
            Some((
                repository(value["repository"].as_str()?).ok()?,
                s(&value, "source").starts_with("https://huggingface.co/"),
            ))
        })
        .or_else(|| crdb::identify(root).ok())
        .or_else(|| {
            known
                .first()
                .map(|r| (s(&r["job"], "repo"), !r["job"]["hub"].is_null()))
        });
    let (repo, hf) = if !req.repo.trim().is_empty() {
        (req.repo.trim().to_owned(), req.hf)
    } else {
        detected.unwrap_or((String::new(), req.hf))
    };
    let repo = if hf {
        repo.trim_start_matches("https://huggingface.co/")
            .trim_start_matches("hf/")
            .to_owned()
    } else {
        repo
    };
    let (prefix, repo) = if hf && repo.starts_with("datasets/") {
        ("datasets/", &repo[9..])
    } else if hf && repo.starts_with("spaces/") {
        ("spaces/", &repo[7..])
    } else {
        ("", repo.trim_start_matches("models/"))
    };
    let repo = if repo.is_empty() {
        String::new()
    } else {
        repository(repo)?
    };
    let mut seen = Map::new();
    if !req.template.is_empty() {
        ensure!(
            req.template.contains("{tag}"),
            "Include the release tag in the name"
        )
    }
    let mut duplicates = vec![];
    if deep {
        for (name, d) in &files {
            if let Some(other) = seen.insert(d.clone(), name.clone()) {
                duplicates.push(format!("{other} = {name}"))
            }
            if name.ends_with(".sha256") {
                let p = root.join(name);
                if p.metadata()?.len() <= 1024 * 1024 {
                    for line in fs::read_to_string(&p).unwrap_or_default().lines() {
                        if let Some((digest, f)) = line.split_once(' ') {
                            let f = f.trim_start().trim_start_matches('*');
                            if digest.len() != 64 || f.contains(['/', '\\', ':']) {
                                continue;
                            }
                            let k = Path::new(name)
                                .parent()
                                .unwrap()
                                .join(f)
                                .to_string_lossy()
                                .into_owned();
                            match files.get(&k) {
                                None => warnings.push(format!("Missing: {k}")),
                                Some(h) if !h.eq_ignore_ascii_case(digest) => {
                                    warnings.push(format!("Digest mismatch: {k}"))
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        for row in &known {
            if row["state"] == "done" {
                let path = PathBuf::from(s(&row["result"], "path"));
                if let Ok(rel) = path.strip_prefix(root) {
                    if path.is_dir() && row["result"]["flat"] != true {
                        if let Some(expected) = row["result"]["hashes"].as_object() {
                            for (file, digest) in expected {
                                let key = rel.join(file).to_string_lossy().into_owned();
                                if files.get(&key).map(String::as_str) != digest.as_str() {
                                    warnings.push(format!("Missing or changed: {key}"))
                                }
                            }
                            continue;
                        }
                    }
                }
                progress::check()?;
                if let Err(e) = maintenance::verify_row(row) {
                    warnings.push(format!("{}: {e}", s(&row["job"], "name")))
                }
            }
        }
    }
    if !repo.is_empty() {
        let url = if hf {
            format!("https://huggingface.co/{prefix}{repo}")
        } else {
            format!("https://github.com/{repo}")
        };
        let docs = if hf {
            vec![(
                "HuggingFace-Repository.url",
                format!("[InternetShortcut]\r\nURL={url}\r\n"),
            )]
        } else {
            vec![
                (
                    "GitHub-Repository.url",
                    format!("[InternetShortcut]\r\nURL={url}\r\n"),
                ),
                (
                    "GitHub-Releases.url",
                    format!("[InternetShortcut]\r\nURL={url}/releases\r\n"),
                ),
                (
                    "SOURCE-CLONE.md",
                    format!("# {repo}\n\n`git clone {url}.git`\n"),
                ),
            ]
        };
        if root.join("Project.crdb").try_exists()? {
            if let Err(e) = crdb::validate(root, &repo) {
                warnings.push(format!("Project.crdb: {e}"));
                let available=db.query_row("SELECT EXISTS(SELECT 1 FROM project_recovery WHERE root=?1 AND repo=?2 COLLATE NOCASE)",[root.to_string_lossy().as_ref(),repo.as_str()],|r|r.get::<_,bool>(0)).unwrap_or(false);
                if available {
                    steps.push(Step {
                        from: String::new(),
                        to: "Project.crdb".into(),
                        body: "restore".into(),
                        stamp: String::new(),
                    });
                }
            }
        } else {
            steps.push(Step {
                from: String::new(),
                to: "Project.crdb".into(),
                body: String::new(),
                stamp: String::new(),
            });
        }
        for (name, body) in docs {
            let path = root.join(name);
            if path.try_exists()? {
                if name.ends_with(".url")
                    && path.is_file()
                    && path.metadata()?.len() < 8192
                    && !fs::read_to_string(&path).unwrap_or_default().contains(&url)
                {
                    warnings.push(format!("Review shortcut: {name}"));
                    let alt = format!("Corrected-{name}");
                    if !root.join(&alt).try_exists()? {
                        steps.push(Step {
                            from: String::new(),
                            to: alt,
                            stamp: hex_digest(Sha256::digest(body.as_bytes())),
                            body,
                        })
                    }
                }
                continue;
            }
            steps.push(Step {
                from: String::new(),
                to: name.into(),
                stamp: hex_digest(Sha256::digest(body.as_bytes())),
                body,
            });
        }
    }
    if !hf && !repo.is_empty() && !known.iter().any(|row| row["manualLink"] == true) {
        let re = regex::Regex::new(
            r"(?i)(?:^|[ _-])((?:v)?\d+\.\d+(?:\.\d+)*(?:-(?:alpha|beta|rc)[.\d-]*)?)(\.zip|\.7z|\.tar\.gz|\.tar\.xz)?$",
        )?;
        let dest = root.join("Releases");
        if dest.try_exists()? {
            catalog::ordinary(&dest, true)?;
        }
        for ent in fs::read_dir(root)? {
            let p = ent?.path();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let Some(c) = re.captures(&name) else {
                continue;
            };
            if !p.is_dir() && c.get(2).is_none() {
                continue;
            }
            if known.iter().any(|r| {
                r["result"]["path"] == json!(p)
                    || r["folder"] == json!(p)
                    || r["result"]["flat"] == true
            }) {
                continue;
            }
            if p.join(".git").exists() || safe(&name) != name {
                continue;
            }
            let label = if req.template.is_empty() {
                name.clone()
            } else {
                let label = req
                    .template
                    .replace("{project}", repo.rsplit('/').next().unwrap())
                    .replace("{tag}", &c[1])
                    + c.get(2).map_or("", |x| x.as_str());
                ensure!(
                    req.template.contains("{tag}") && safe(&label) == label,
                    "Use a safe name with {{tag}}"
                );
                label
            };
            if dest.join(&label).try_exists()? {
                warnings.push(format!("Conflict: {label}"));
                continue;
            }
            if deep && warnings.iter().any(|x| x.contains(&name)) {
                continue;
            }
            let stamp = if !deep {
                String::new()
            } else if p.is_file() {
                files.get(&name).cloned().unwrap_or_default()
            } else {
                let subset: Map = files
                    .iter()
                    .filter_map(|(k, v)| {
                        Path::new(k)
                            .strip_prefix(&name)
                            .ok()
                            .map(|n| (n.to_string_lossy().into_owned(), v.clone()))
                    })
                    .collect();
                if subset.is_empty() {
                    continue;
                }
                hex_digest(Sha256::digest(serde_json::to_vec(&subset)?))
            };
            {
                steps.push(Step {
                    from: name,
                    to: format!("Releases\\{label}"),
                    body: String::new(),
                    stamp,
                })
            }
        }
    }
    steps.sort_by_key(|x| x.to.clone());
    let key = hex_digest(Sha256::digest(serde_json::to_vec(&steps)?));
    Ok(
        json!({"root":req.root,"repo":repo,"hf":hf,"kind":prefix.trim_end_matches('/'),"count":files.len(),"warnings":warnings,"duplicates":duplicates,"key":key,
 "steps":steps.iter().map(|x|json!({"from":x.from,"to":x.to,"restore":x.to=="Project.crdb" && x.body=="restore"})).collect::<Vec<_>>(),"verified":verified,"internal":steps}),
    )
}

fn journal(db: &Connection, id: &str, root: &Path, steps: &[Step], state: &str) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO repairs(id,root,steps,state) VALUES(?1,?2,?3,?4)",
        rusqlite::params![
            id,
            root.to_string_lossy(),
            serde_json::to_string(steps)?,
            state
        ],
    )?;
    Ok(())
}
fn mutate(db: &Connection, root: &Path, steps: &[Step]) -> Result<String> {
    ensure!(!steps.is_empty(), "Select an action");
    let mut targets = std::collections::HashSet::new();
    for op in steps {
        ensure!(
            targets.insert(op.to.to_lowercase()) && !root.join(&op.to).try_exists()?,
            "Conflict: {}",
            op.to
        );
        if !op.from.is_empty() {
            ensure!(
                fingerprint(&root.join(&op.from))? == op.stamp,
                "Source changed"
            )
        }
    }
    progress::phase("commit")?;
    let id = uuid::Uuid::new_v4().to_string();
    journal(db, &id, root, &[], "pending")?;
    for (i, op) in steps.iter().enumerate() {
        layout::safe_root(root)?;
        let to = root.join(&op.to);
        if op.from.is_empty() {
            let mut out = fs::File::create_new(&to)?;
            out.write_all(op.body.as_bytes())?;
            out.sync_all()?;
        } else {
            layout::destination(root, false, "version")?;
            layout::move_new(&root.join(&op.from), &to)?;
        }
        journal(db, &id, root, &steps[..=i], "pending")?;
    }
    journal(db, &id, root, steps, "done")?;
    Ok(id)
}
fn undo(db: &Connection, id: &str, root: &Path) -> Result<()> {
    let raw: String = db.query_row(
        "SELECT steps FROM repairs WHERE id=?1 AND root=?2 AND state!='undone'",
        rusqlite::params![id, root.to_string_lossy()],
        |r| r.get(0),
    )?;
    let mut steps: Vec<Step> = serde_json::from_str(&raw)?;
    let records = tracked(db, root)?;
    ensure!(
        !records.iter().any(|r| r["manualLink"] == true),
        "Unlink the manual inventory before undo"
    );
    for op in &steps {
        let to = root.join(&op.to);
        ensure!(
            layout::valid_parent(root, &to) && fingerprint(&to)? == op.stamp,
            "Changed after repair: {}",
            op.to
        );
        ensure!(
            !records
                .iter()
                .any(|r| r["result"]["path"] == json!(to) || r["folder"] == json!(to)),
            "Linked in library. Unlink first without deleting files."
        );
        if !op.from.is_empty() {
            ensure!(
                safe(&op.from) == op.from && !root.join(&op.from).try_exists()?,
                "Original path occupied"
            )
        } else {
            ensure!(
                to.parent() == Some(root)
                    && to.is_file()
                    && hex_digest(Sha256::digest(op.body.as_bytes())) == op.stamp,
                "Invalid generated document"
            )
        }
    }
    while let Some(op) = steps.pop() {
        let to = root.join(&op.to);
        ensure!(fingerprint(&to)? == op.stamp, "Changed since preview");
        if op.from.is_empty() {
            fs::remove_file(to)?
        } else {
            layout::move_new(&to, &root.join(&op.from))?
        }
        journal(db, id, root, &steps, "pending")?;
    }
    journal(db, id, root, &[], "undone")
}
pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS repairs(id TEXT PRIMARY KEY,root TEXT,steps TEXT,state TEXT)",
    )?;
    Ok(())
}
#[tauri::command]
pub async fn repair(app: tauri::AppHandle, action: String, input: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move||->Result<Value>{
    let mut db=database(&app)?;
    init(&db)?;
    if action=="history"{
      let mut q=db.prepare("SELECT id,root,state FROM repairs ORDER BY rowid DESC LIMIT 100")?;
      let list=q.query_map([],|r|Ok(json!({"id":r.get::<_,String>(0)?,"root":r.get::<_,String>(1)?,"state":r.get::<_,String>(2)?})))?.collect::<Result<Vec<_>,_>>()?;
      return Ok(json!(list))
    }
    let _session=progress::Session::start(&action,input["workers"].as_u64().unwrap_or(1) as usize,input["eco"]==true)?;
    let req:Request=serde_json::from_value(input.clone())?;
    let root=Path::new(&req.root);
    layout::safe_root(root)?;
    let _lock=hf::try_lock_root(root)?;
    {
        organize::check_no_pending_jobs(&db,root)?;
        ensure!(!tracked(&db,root)?.iter().any(|r|r["state"]=="active"),"Active project");
    }
    if action=="events"{return crdb::history(root)}
    if action=="details"{return crdb::details(root)}
    if action=="rebuild" {
        let preview=plan(&db,&req)?;
        ensure!(preview["key"]==input["key"],"Preview changed");
        let repo=s(&preview,"repo");
        ensure!(!repo.is_empty(),"Identify the repository first");
        let mut files=Map::new();
        let mut warnings=vec![];
        inspect(root,root,true,&mut files,&mut warnings,Some(&db),false)?;
        progress::phase("commit")?;
        if crdb::validate(root,&repo).is_err() && crdb::restore(&db,root,&repo).unwrap_or(false){return Ok(json!(root.join("Project.crdb")))}
        return crdb::recover(root,&repo,&json!(files));
    }
    if action=="link"{
        ensure!(!req.hf,"Use the Hugging Face link tool");
        let repo=repository(&req.repo)?;
        ensure!(tracked(&db,root)?.is_empty(),"Folder already registered");
        let mut files=Map::new();
        let mut warnings=Vec::new();
        walk(root,root,true,&mut files,&mut warnings)?;
        ensure!(!files.is_empty() && warnings.is_empty(),"Resolve warnings before linking");
        let bytes=files.keys().try_fold(0u64,|total,key|->Result<u64>{Ok(total.saturating_add(root.join(key).metadata()?.len()))})?;
        let id=uuid::Uuid::new_v4().to_string();
        let row=json!({"manualLink":true,"root":root,"state":"done","folder":root,
        "time":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs(),
        "job":{"id":id,"batch":id,"repo":repo,"name":repo,"dir":root.parent(),"branch":"","home":"","engine":"none","speed":0,"parallel":1,"docs":false,"links":false,"ar":false,
        "r":{"tag":"local","pre":false,"date":"","latest":false,"body":"","files":[]}},
        "result":{"kind":"Local","path":root,"bytes":bytes,"count":files.len(),"hashes":files}});
        save(&app,&id,&row)?;
        return Ok(json!(true))
    }
    if action=="undo"{progress::phase("commit")?;}
    if action=="undo" && input["state"]=="organized"{
       layout::restore(&mut db,root,&s(&input,"id"),|id|removal::Guard::acquire(&app,id))?;
       return Ok(json!(true))
    }
    if action=="undo"{undo(&db,&s(&input,"id"),root)?;
    if root.join("Project.crdb").exists(){crdb::project(root,"","","undo",&json!({"id":input["id"]}),&Value::Null)?;crdb::checkpoint(&app,root,&crdb::identify(root)?.0)?;}
    return Ok(json!(true))}
    let mut report=plan(&db,&req)?;
    let verified:Map=serde_json::from_value(report.as_object_mut().unwrap().remove("verified").unwrap())?;
    let steps:Vec<Step>=serde_json::from_value(report.as_object_mut().unwrap().remove("internal").unwrap())?;
    if action=="scan"{progress::check()?;report["metrics"]=progress::repair_status("status".into());report["metrics"]["active"]=json!(false);report["metrics"]["phase"]=json!("complete");return Ok(report)}
    ensure!(action=="apply" && report["key"]==input["key"],"Preview has changed. Scan again");
    let choices:Vec<usize>=serde_json::from_value(input["choices"].clone())?;
    let mut selected:Vec<_>=steps.into_iter().enumerate().filter(|(i,_)|choices.contains(i)).map(|(_,s)|s).collect();
    for step in &mut selected{if !step.from.is_empty() && step.stamp.is_empty(){step.stamp=fingerprint(&root.join(&step.from))?;}}
    progress::check()?;
    let create=selected.iter().any(|op|op.to=="Project.crdb");
    selected.retain(|op|op.to!="Project.crdb");
    let actions=selected.iter().map(|op|json!({"from":op.from,"to":op.to})).collect::<Vec<_>>();
    let repo=s(&report,"repo");
    if root.join("Project.crdb").exists(){
        if create{progress::phase("commit")?;crdb::restore(&db,root,&repo)?;}
        else{crdb::validate(root,&repo)?;}
    }
    if create {
        progress::phase("commit")?;
        crdb::project(root,&repo,"","registered",&json!({"imported":verified.len()}),&json!(verified))?;
    }
    let id=if selected.is_empty()&&create{String::new()}else{mutate(&db,root,&selected)?};
    if root.join("Project.crdb").exists(){
       crdb::project(root,&repo,"","repair",&json!({"id":id,"mode":req.mode,"actions":actions}),&Value::Null)?;
    }
    if root.join("Project.crdb").exists(){crdb::checkpoint(&app,root,&repo)?;}
    Ok(json!(id))
 }).await.map_err(|e|e.to_string())?.map_err(|e|e.to_string())
}
#[test]
fn manual_preview_repair_protection_undo() -> Result<()> {
    let root = new_dir(&std::env::temp_dir(), "repair-manual")?;
    let db = open_library(Path::new(":memory:"))?;
    init(&db)?;
    let old = new_dir(&root, "Demo v1.2")?;
    fs::write(old.join("a.txt"), "sample")?;
    fs::write(root.join("user.txt"), "sample")?;
    fs::write(root.join("README.md"), "manual")?;
    let req = Request {
        root: root.to_string_lossy().into_owned(),
        repo: "dev/demo".into(),
        mode: "deep".into(),
        hf: false,
        template: String::new(),
        force: false,
        hashes: false,
        archives: false,
    };
    let report = plan(&db, &req)?;
    assert_eq!(report["duplicates"].as_array().unwrap().len(), 1);
    assert!(!root.join("Releases").exists());
    let mut steps: Vec<Step> = serde_json::from_value(report["internal"].clone())?;
    steps.retain(|op| op.to != "Project.crdb");
    let id = mutate(&db, &root, &steps)?;
    let p = root.join("Releases/Demo v1.2/a.txt");
    assert_eq!(fs::read(&p)?, b"sample");
    fs::write(&p, "edited")?;
    assert!(undo(&db, &id, &root).is_err());
    fs::write(&p, "sample")?;
    undo(&db, &id, &root)?;
    assert_eq!(fs::read(old.join("a.txt"))?, b"sample");
    assert_eq!(fs::read(root.join("README.md"))?, b"manual");
    fs::remove_dir_all(root)?;
    Ok(())
}
