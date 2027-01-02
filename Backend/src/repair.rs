//! Local-only repair. A preview never grants authority to arbitrary frontend paths.
use super::*;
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
}
pub(super) fn walk(
    dir: &Path,
    base: &Path,
    deep: bool,
    files: &mut Map,
    warnings: &mut Vec<String>,
) -> Result<()> {
    ensure!(
        dir.strip_prefix(base)?.components().count() < 64,
        "Folder nesting exceeds 64"
    );
    for entry in fs::read_dir(dir)? {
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
            walk(&p, base, deep, files, warnings)?;
            continue;
        }
        let size = p.metadata()?.len();
        if name.ends_with(".partial") {
            warnings.push(format!("Incomplete: {name}"))
        }
        let digest = if deep {
            hash(fs::File::open(&p)?)?.1
        } else {
            size.to_string()
        };
        if deep && name.to_ascii_lowercase().ends_with(".zip") {
            let result = (|| -> Result<()> {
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
                            &mut entry.by_ref().take(expected.saturating_add(1)),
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
        } else if deep && archives::special(&p) && archives::audit(&p).is_err() {
            warnings.push(format!("Review archive: {name}"))
        }
        files.insert(name, digest);
    }
    Ok(())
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
    let deep = req.mode != "quick";
    walk(root, root, deep, &mut files, &mut warnings)?;
    let detected = origin(root).or_else(|| {
        known
            .first()
            .map(|r| (s(&r["job"], "repo"), !r["job"]["hub"].is_null()))
    });
    let (repo, hf) = if !req.repo.trim().is_empty() {
        (req.repo.trim().to_owned(), req.hf)
    } else {
        detected.unwrap_or((String::new(),req.hf))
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
    if !req.template.is_empty(){ensure!(req.template.contains("{tag}"),"Include the release tag in the name")}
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
        let mut docs = if hf {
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
                (
                    "README.md",
                    format!("# [{repo}]({url})\n\n[Releases]({url}/releases)\n"),
                ),
            ]
        };
        if deep && !files.is_empty() {
            docs.push((
                "Manifest.json",
                serde_json::to_string_pretty(
                    &json!({"repository":repo,"source":url,"local_sha256":files}),
                )?,
            ));
            docs.push((
                "Checksums.sha256",
                files
                    .iter()
                    .filter(|(n, _)| !n.contains(['\\', '/']))
                    .map(|(n, d)| format!("{d}  {n}\r\n"))
                    .collect(),
            ));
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
            if let Ok(stamp) = fingerprint(&p) {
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
 "steps":steps.iter().map(|x|json!({"from":x.from,"to":x.to})).collect::<Vec<_>>(),"internal":steps}),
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
    let mut prepared = steps.to_vec();
    // Generate the manifest against selected destinations, even after a partial selection.
    if let Some(manifest) = prepared.iter_mut().find(|s| s.to == "Manifest.json") {
        let mut value: Value = serde_json::from_str(&manifest.body)?;
        if let Some(entries) = value["local_sha256"].as_object_mut() {
            let old = std::mem::take(entries);
            for (name, digest) in old {
                let mut new = PathBuf::from(&name);
                for item in steps.iter().filter(|s| !s.from.is_empty()) {
                    if let Ok(rest) = Path::new(&name).strip_prefix(&item.from) {
                        new = if rest.as_os_str().is_empty() {
                            PathBuf::from(&item.to)
                        } else {
                            Path::new(&item.to).join(rest)
                        };
                        break;
                    }
                }
                entries.insert(new.to_string_lossy().into_owned(), digest);
            }
        }
        manifest.body = serde_json::to_string_pretty(&value)?;
        manifest.stamp = hex_digest(Sha256::digest(manifest.body.as_bytes()));
    }
    if let Some(sum) = prepared.iter_mut().find(|s| s.to == "Checksums.sha256") {
        sum.body = sum
            .body
            .lines()
            .filter(|line| {
                !steps.iter().any(|step| {
                    !step.from.is_empty()
                        && line.split_once("  ").is_some_and(|(_, f)| f == step.from)
                })
            })
            .map(|line| format!("{line}\r\n"))
            .collect();
        sum.stamp = hex_digest(Sha256::digest(sum.body.as_bytes()));
    }
    let steps = &prepared[..];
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
    let req:Request=serde_json::from_value(input.clone())?;
    let root=Path::new(&req.root);
    layout::safe_root(root)?;
    let _lock=hf::try_lock_root(root)?;
    {
        organize::check_no_pending_jobs(&db,root)?;
        ensure!(!tracked(&db,root)?.iter().any(|r|r["state"]=="active"),"Active project");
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
    if action=="undo" && input["state"]=="organized"{
       layout::restore(&mut db,root,&s(&input,"id"),|id|removal::Guard::acquire(&app,id))?;
       return Ok(json!(true))
    }
    if action=="undo"{undo(&db,&s(&input,"id"),root)?;return Ok(json!(true))}
    let mut report=plan(&db,&req)?;
    let steps:Vec<Step>=serde_json::from_value(report.as_object_mut().unwrap().remove("internal").unwrap())?;
    if action=="scan"{return Ok(report)}
    ensure!(action=="apply" && report["key"]==input["key"],"Preview has changed. Scan again");
    let choices:Vec<usize>=serde_json::from_value(input["choices"].clone())?;
    let selected:Vec<_>=steps.into_iter().enumerate().filter(|(i,_)|choices.contains(i)).map(|(_,s)|s).collect();
    Ok(json!(mutate(&db,root,&selected)?))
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
    };
    let report = plan(&db, &req)?;
    assert_eq!(report["duplicates"].as_array().unwrap().len(), 1);
    assert!(!root.join("Releases").exists());
    let steps: Vec<Step> = serde_json::from_value(report["internal"].clone())?;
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
