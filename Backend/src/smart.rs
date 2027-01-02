//! Non-destructive reconciliation. The client sends selections, never download URLs.
use super::*;
use std::collections::{HashMap, HashSet};

static UPDATE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Clone, Debug)]
struct Found {
    path: PathBuf,
    entry: Option<usize>,
    digest: String,
    bytes: u64,
    valid: bool,
}

#[derive(Serialize)]
struct Line {
    tag: String,
    name: String,
    status: String,
    path: String,
    size: u64,
    source: bool,
    pre: bool,
    new: bool,
    #[serde(skip)]
    found: Option<Found>,
}
fn check_root(root: &Path) -> Result<()> {
    ensure!(
        root.is_absolute() && root.parent().is_some(),
        "Choose a project directory"
    );
    for p in root.ancestors().filter(|p| p.parent().is_some()) {
        catalog::ordinary(p, true)?;
    }
    Ok(())
}
fn discover(root: &Path) -> Option<String> {
    let file = root.join("GitHub-Repository.url");
    catalog::ordinary(&file, false).ok()?;
    if file.metadata().ok()?.len() > 8192 {
        return None;
    }
    fs::read_to_string(file).ok()?.lines().find_map(|s| {
        s.trim()
            .strip_prefix("URL=")
            .and_then(|u| repository(u).ok())
    })
}
#[tauri::command]
pub fn smart_origin(root: String) -> Option<String> {
    let p = Path::new(&root);
    check_root(p).ok()?;
    discover(p)
}
fn version(t: &str) -> &str {
    t.strip_prefix(['v', 'V'])
        .filter(|s| s.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(t)
}
fn belongs(label: &str, tag: &str) -> bool {
    let key = version(tag).to_lowercase();
    if key.is_empty() {
        return false;
    }
    let lower = label.to_lowercase();
    let stem = [".tar.gz", ".tar.xz", ".7z", ".zip"]
        .iter()
        .find_map(|e| lower.strip_suffix(e))
        .unwrap_or(&lower);
    stem.match_indices(&key).any(|(i, _)| {
        let left = stem[..i].strip_suffix('v').unwrap_or(&stem[..i]);
        let right = &stem[i + key.len()..];
        (left.is_empty() || left.ends_with([' ', '-', '_', '(']))
            && (right.is_empty()
                || right.starts_with([' ', ')', '_'])
                || right.starts_with("-update"))
    })
}
fn names(repo: &str, t: &str, a: &Asset) -> Vec<String> {
    let mut out = vec![a.name.to_lowercase()];
    if a.source {
        let n = repo.split('/').next_back().unwrap().to_lowercase();
        for v in [version(t), t] {
            out.push(format!("{n}-{}.zip", v.to_lowercase()));
            out.push(format!("source-{}.zip", v.to_lowercase()));
        }
    }
    out
}
fn check(a: &Asset, x: &Found) -> bool {
    x.valid
        && x.bytes > 0
        && (a.source || a.size == x.bytes)
        && (a.digest.is_empty()
            || a.digest
                .eq_ignore_ascii_case(&format!("sha256:{}", x.digest)))
}
fn add(map: &mut HashMap<String, Vec<Found>>, key: String, x: Found) {
    map.entry(key).or_default().push(x)
}
fn source_valid<R: Read + std::io::Seek>(reader: R) -> bool {
    let Ok(mut z) = zip::ZipArchive::new(reader) else {
        return false;
    };
    let mut left = 4u64 << 30;
    if z.is_empty() {
        return false;
    }
    for i in 0..z.len() {
        let Ok(mut f) = z.by_index(i) else {
            return false;
        };
        if f.size() > left || f.enclosed_name().is_none() {
            return false;
        }
        left -= f.size();
        let n = f.size();
        if std::io::copy(&mut f.by_ref().take(n + 1), &mut std::io::sink()).ok() != Some(n) {
            return false;
        }
    }
    true
}
fn same_snapshot(x:&Found,a:&Asset)->bool{
    let load=||->Result<bool>{
        let text=if x.entry.is_some(){
            catalog::zip_manifest(fs::File::open(&x.path)?)?.context("Missing snapshot metadata")?
        }else{
            let p=x.path.with_file_name("Manifest.json");
            catalog::ordinary(&p,false)?;
            ensure!(p.metadata()?.len()<=8<<20,"Oversized manifest");
            fs::read_to_string(p)?
        };
        let record:Value=serde_json::from_str(&text)?;
        let sha=a.url.rsplit('/').next().unwrap_or_default();
        Ok(sha.len()==40 && record["sha"]==sha && record["hashes"][&a.name]==x.digest)
    };
    load().unwrap_or(false)
}
fn inventory_for(root: &Path, p: &Project) -> Result<(Vec<Line>, Vec<String>)> {
    check_root(root)?;
    let mut warnings = vec![];
    let mut wanted = HashSet::new();
    let mut sources = HashSet::new();
    let mut counts = HashMap::new();
    for r in &p.releases {
        for a in &r.files {
            for n in names(&p.repo, &r.tag, a)
                .into_iter()
                .collect::<HashSet<_>>()
            {
                wanted.insert(n.clone());
                *counts.entry(n.clone()).or_insert(0usize) += 1;
                if a.source {
                    sources.insert(n);
                }
            }
        }
    }
    let mut paths = vec![];
    let mut stack = vec![(root.to_owned(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        for e in fs::read_dir(dir)? {
            let e = e?;
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let sub = e.file_type()?.is_dir();
            if catalog::ordinary(&path, sub).is_err() {
                warnings.push(name);
                continue;
            }
            if sub {
                if depth < 5 {
                    stack.push((path, depth + 1))
                } else {
                    warnings.push(name)
                }
            } else {
                paths.push(path)
            }
            ensure!(
                paths.len() + stack.len() < 100000,
                "Too many entries. Choose a smaller folder."
            );
        }
    }
    paths.sort();
    let mut map = HashMap::new();
    for path in paths {
        let label = path.strip_prefix(root)?.to_string_lossy().to_string();
        let n = path.file_name().unwrap().to_string_lossy().to_lowercase();
        let key = n.rsplit_once(" - ").map_or(n.as_str(), |(_, s)| s);
        if wanted.contains(&n) || wanted.contains(key) {
            let key = if wanted.contains(&n) { &n } else { key };
            let (bytes, digest) = hash(fs::File::open(&path)?)?;
            let valid = !sources.contains(key) || source_valid(fs::File::open(&path)?);
            add(
                &mut map,
                key.to_owned(),
                Found {
                    path,
                    entry: None,
                    digest,
                    bytes,
                    valid,
                },
            );
        } else if n.ends_with(".zip") {
            let Ok(mut zip) = zip::ZipArchive::new(fs::File::open(&path)?) else {
                warnings.push(label);
                continue;
            };
            for i in 0..zip.len() {
                let Ok(mut f) = zip.by_index(i) else {
                    warnings.push(label.clone());
                    continue;
                };
                if f.is_dir() {
                    continue;
                }
                let Some(name) = f
                    .enclosed_name()
                    .and_then(|v| v.file_name().map(|v| v.to_string_lossy().to_lowercase()))
                else {
                    warnings.push(label.clone());
                    continue;
                };
                if !wanted.contains(&name) {
                    continue;
                }
                let len = f.size();
                if len > 64u64 << 30 {
                    warnings.push(label.clone());
                    continue;
                }
                let mut valid = true;
                let result = if sources.contains(&name) && len <= 64 << 20 {
                    let mut data = Vec::new();
                    let read = f.by_ref().take(len + 1).read_to_end(&mut data);
                    valid = read.is_ok() && source_valid(std::io::Cursor::new(&data));
                    hash(data.as_slice())
                } else {
                    hash(f.by_ref().take(len + 1))
                };
                let (bytes, digest) = result.unwrap_or_default();
                if !valid || bytes != len {
                    warnings.push(label.clone())
                }
                add(
                    &mut map,
                    name,
                    Found {
                        path: path.clone(),
                        entry: Some(i),
                        digest,
                        bytes,
                        valid: valid && bytes == len,
                    },
                );
            }
        } else if archives::special(&path) {
            match archives::audit(&path) {
                Ok(items) => {
                    for (name, digest) in items {
                        let key = name.to_lowercase();
                        if wanted.contains(&key) {
                            add(
                                &mut map,
                                key,
                                Found {
                                    path: path.clone(),
                                    entry: None,
                                    digest,
                                    bytes: u64::MAX,
                                    valid: true,
                                },
                            )
                        }
                    }
                }
                Err(_) => warnings.push(label),
            }
        }
    }
    let mut lines = vec![];
    for r in &p.releases {
        let start = lines.len();
        for a in &r.files {
            let mut best = None;
            let mut rank = 0;
            for key in names(&p.repo, &r.tag, a) {
                for x in map.get(&key).into_iter().flatten() {
                    let rel = x.path.strip_prefix(root)?;
                    let snapshot=a.source && r.tag==format::SNAPSHOT_TAG;
                    if snapshot && !same_snapshot(x,a){continue;}
                    let matched = snapshot || rel
                        .iter()
                        .any(|part| belongs(&part.to_string_lossy(), &r.tag));
                    let exact = !a.digest.is_empty()
                        && a.digest
                            .eq_ignore_ascii_case(&format!("sha256:{}", x.digest));
                    if !matched
                        && (x.entry.is_some() || x.bytes == u64::MAX)
                        && p.releases
                            .iter()
                            .any(|other| belongs(&rel.display().to_string(), &other.tag))
                    {
                        continue;
                    }
                    if !matched && !exact && rel.components().count() > 1 && !belongs(&key, &r.tag)
                    {
                        continue;
                    }
                    if !matched && !exact && counts[&key] > 1 {
                        continue;
                    }
                    if !matched
                        && !exact
                        && counts[&key] == 1
                        && !a.source
                        && !belongs(&key, &r.tag)
                        && !a.name.contains(version(&r.tag))
                        && p.releases.len() > 1
                    {
                        continue;
                    }
                    let ok = check(a, x) || (x.bytes == u64::MAX && (exact || a.digest.is_empty()));
                    let score = if ok {
                        if exact {
                            4
                        } else {
                            3
                        }
                    } else if matched || a.name.contains(version(&r.tag)) {
                        2
                    } else {
                        1
                    };
                    if score > rank {
                        best = Some(x.clone());
                        rank = score
                    }
                }
            }
            let status = match rank {
                4 => "verified",
                3 => "local",
                2 => "damaged",
                1 => "review",
                _ => "missing",
            };
            let path = best
                .as_ref()
                .map(|x| x.path.strip_prefix(root).unwrap().display().to_string())
                .unwrap_or_default();
            lines.push(Line {
                tag: r.tag.clone(),
                name: a.name.clone(),
                status: status.into(),
                path,
                size: a.size,
                source: a.source,
                pre: r.pre,
                new: false,
                found: best,
            });
        }
        let new = lines[start..].iter().all(|l| l.found.is_none());
        for l in &mut lines[start..] {
            l.new = new
        }
    }
    warnings.sort();
    warnings.dedup();
    Ok((lines, warnings))
}

async fn plan(repo: &str, root: &Path) -> Result<(Project, Vec<Line>, Vec<String>, String)> {
    check_root(root)?;
    let repo = repository(repo)?;
    if let Some(actual) = discover(root) {
        ensure!(
            repo.eq_ignore_ascii_case(&actual),
            "Repository does not match GitHub-Repository.url"
        )
    }
    let project = analyze(repo, root.display().to_string(), Some(false))
        .await
        .map_err(anyhow::Error::msg)?;
    let dir = root.to_owned();
    tokio::task::spawn_blocking(move || {
        let (lines, warnings) = inventory_for(&dir, &project)?;
        let mut hash = Sha256::new();
        hash.update(serde_json::to_vec(&(
            &dir,
            &project.repo,
            &project.releases,
            &lines,
            &warnings,
        ))?);
        for l in &lines {
            if let Some(x) = &l.found {
                hash.update(x.digest.as_bytes())
            }
        }
        Ok((project, lines, warnings, crate::hex_digest(hash.finalize())))
    })
    .await?
}

#[tauri::command]
pub async fn smart_scan(repo: String, root: String) -> Result<Value, String> {
    analysis::refresh_repository(&repository(&repo).map_err(|e|e.to_string())?);
    let (p, lines, warnings, key) = plan(&repo, Path::new(&root))
        .await
        .map_err(|e| e.to_string())?;
    let first= !Path::new(&root).join("Releases").exists() && p.releases.iter().any(|r|r.tag!=format::SNAPSHOT_TAG)
        && (crdb::was_snapshot(Path::new(&root)) || fs::read_dir(&root).into_iter().flatten().flatten().any(|e|{
            let name=e.file_name().to_string_lossy().to_lowercase();
            name.ends_with(" - source") || name.ends_with(" - source.zip") || name=="source.zip"
        }));
    Ok(json!({"first":first,"repo":p.repo,"lines":lines,"warnings":warnings,"key":key,"free":p.free}))
}

fn seed(folder: &Path, a: &Asset, x: &Found) -> Result<()> {
    ensure!(safe(&a.name) == a.name, "Unsafe asset name");
    catalog::ordinary(&x.path, false)?;
    let dest = folder.join(&a.name);
    let mut out = fs::File::create_new(&dest)?;
    let input = fs::File::open(&x.path)?;
    if let Some(i) = x.entry {
        let mut z = zip::ZipArchive::new(input)?;
        std::io::copy(&mut z.by_index(i)?.take(x.bytes + 1), &mut out)?;
    } else {
        std::io::copy(&mut input.take(x.bytes + 1), &mut out)?;
    }
    out.sync_all()?;
    ensure!(
        hash(fs::File::open(dest)?)?.1 == x.digest,
        "Local copy changed. Scan again."
    );
    Ok(())
}
async fn update(
    app: &tauri::AppHandle,
    repo: String,
    root: PathBuf,
    key: String,
    choices: Vec<usize>,
    zip: bool,
    merge: bool,
    label: String,
    ar: bool,
) -> Result<Value> {
    let _guard = UPDATE.try_lock().context("Another update is running")?;
    let owner = accounts::identity()?;
    let (p, lines, _, current) = plan(&repo, &root).await?;
    ensure!(key == current, "Preview changed. Scan again.");
    let chosen: HashSet<_> = choices.into_iter().collect();
    ensure!(
        !chosen.is_empty()
            && chosen.iter().all(|i| lines
                .get(*i)
                .is_some_and(|l| matches!(l.status.as_str(), "missing" | "damaged"))),
        "Invalid selection"
    );
    let batch = uuid::Uuid::new_v4().to_string();
    let mut outputs = vec![];
    let mut offset = 0;
    for mut r in p.releases {
        let start = offset;
        offset += r.files.len();
        if !(start..offset).any(|i| chosen.contains(&i)) {
            continue;
        }
        check_root(&root)?;
        ensure!(
            accounts::identity()? == owner,
            "Account changed. Scan again."
        );
        let mut copies = vec![];
        for (i, a) in r.files.iter_mut().enumerate() {
            let l = &lines[start + i];
            a.selected = chosen.contains(&(start + i)) || (a.source && lines[start].new);
            if merge && zip && matches!(l.status.as_str(), "local" | "verified") {
                if let Some(x) = &l.found {
                    if x.bytes != u64::MAX {
                        copies.push((a.clone(), x.clone()));
                        a.selected = true;
                    }
                }
            }
        }
        let proj_label = if label.trim().is_empty() {
            p.repo.split('/').next_back().unwrap()
        } else {
            label.trim()
        };
        let base = safe(&if r.tag == format::SNAPSHOT_TAG {
            format!("{proj_label} - Source")
        } else {
            format!("{proj_label} {}", r.tag)
        });
        let releases = layout::destination(&root, false, &r.tag)?;
        let mut folder = None;
        for i in 0..1000 {
            let name = if i == 0 && lines[start].new {
                base.clone()
            } else {
                format!("{base} - Update {}", i + 1)
            };
            let path = releases.join(&name);
            if releases.join(format!("{name}.zip")).symlink_metadata().is_ok() {
                continue;
            }
            match fs::create_dir(&path) {
                Ok(()) => {
                    folder = Some(path);
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        let folder = folder.context("No free destination")?;
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        let job = Job {
            hub: None,
            project_name: label.clone(),
            eco: true,
            html: true,
            batch: batch.clone(),
            id: uuid::Uuid::new_v4().to_string(),
            dir: root.parent().unwrap().display().to_string(),
            repo: p.repo.clone(),
            home: p.home.clone(),
            branch: p.branch.clone(),
            name,
            r,
            engine: if zip { "zip" } else { "none" }.into(),
            speed: 0,
            parallel: 3,
            lanes: 4,
            flat: false,
            docs: true,
            links: true,
            ar,
        };
        let _guard = removal::Guard::acquire(app, &job.id)?;
        let mut row = json!({"job":job,"smart":true,"root":root,"folder":folder,"state":"active","time":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs()});
        app.emit("smart-step", json!({"tag":job.r.tag,"id":job.id}))?;
        let dir = folder.clone();
        tokio::task::spawn_blocking(move || -> Result<()> {
            for (a, x) in copies {
                seed(&dir, &a, &x)?
            }
            Ok(())
        })
        .await??;
        let tracker = metrics::JobTracker::start(None, false);
        save(app, &job.id, &row)?;
        let _priority=repair_progress::Download::begin();
        let result = accounts::SESSION
            .scope(
                owner.clone(),
                download_release(app, &job, &root, &folder, &mut row, &tracker),
            )
            .await;
        match result {
            Ok(data) => {
                row.as_object_mut().unwrap().remove("packing");
                row["state"] = json!("done");
                row["summary"] = json!(tracker.finalize("done"));
                outputs.push(data["path"].clone());
                row["result"] = data;
            }
            Err(e) => {
                row["state"] = json!("failed");
                row["error"] = json!(e.to_string());
                row["summary"] = json!(tracker.finalize("failed"));
                save(app, &job.id, &row)?;
                return Err(e);
            }
        }
        save(app, &job.id, &row)?;
        crdb::project(&root,&job.repo,&job.r.tag,"update",&json!({"bytes":row["result"]["bytes"]}),&row["result"]["hashes"])?;
        crdb::checkpoint(app,&root,&job.repo)?;
    }
    Ok(json!(outputs))
}
#[tauri::command]
pub async fn smart_apply(
    app: tauri::AppHandle,
    repo: String,
    root: String,
    key: String,
    choices: Vec<usize>,
    zip: bool,
    merge: bool,
    label: String,
    ar: bool,
) -> Result<Value, String> {
    update(&app, repo, root.into(), key, choices, zip, merge, label, ar)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_version() {
        assert!(belongs("RustyRAR v0.3.1.zip", "v0.3.1"));
        assert!(!belongs("RustyRAR v0.3.19.zip", "v0.3.1"));
        assert!(belongs("RustyRAR v0.3.1 - Update 1.zip", "v0.3.1"));
    }
    #[test]
    fn snapshot_identity_requires_commit_and_hash()->Result<()>{
        let root=new_dir(&std::env::temp_dir(),"snapshot-id")?;
        let path=root.join("Source.zip");
        fs::write(&path,"abc")?;
        let digest=hash(fs::File::open(&path)?)?.1;
        let sha="a".repeat(40);
        let mut asset=Asset{name:"Source.zip".into(),size:0,digest:String::new(),url:format!("https://api.github.com/repos/a/b/zipball/{sha}"),selected:true,source:true};
        let mut found=Found{path,entry:None,digest:digest.clone(),bytes:3,valid:true};
        fs::write(root.join("Manifest.json"),json!({"sha":sha,"hashes":{"Source.zip":digest}}).to_string())?;
        assert!(same_snapshot(&found,&asset));
        asset.url.push('b');
        assert!(!same_snapshot(&found,&asset));
        asset.url.pop();
        found.digest.clear();
        assert!(!same_snapshot(&found,&asset));
        fs::remove_dir_all(root)?;
        Ok(())
    }
    #[test]
    fn manual_files_and_zip() -> Result<()> {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir)?;
        let asset = Asset {
            name: "demo.exe".into(),
            size: 3,
            digest: format!("sha256:{}", crate::hex_digest(Sha256::digest(b"abc"))),
            url: String::new(),
            selected: false,
            source: false,
        };
        let mut p = Project {
            source_info: None,
            repo: "a/demo".into(),
            branch: String::new(),
            home: String::new(),
            free: 0,
            existing: vec![],
            releases: vec![],
        };
        for tag in ["v1", "v10"] {
            p.releases.push(Release {
                tag: tag.into(),
                date: String::new(),
                body: String::new(),
                direct: false,
                latest: false,
                pre: false,
                files: vec![asset.clone()],
            })
        }
        let zip = dir.join("demo v10.zip");
        let mut z = zip::ZipWriter::new(fs::File::create_new(&zip)?);
        z.start_file("folder/demo.exe", zip::write::SimpleFileOptions::default())?;
        z.write_all(b"abc")?;
        drop(z.finish()?);
        let path = dir.join("demo v1");
        fs::create_dir(&path)?;
        put(path.join("demo.exe"), "bad")?;
        let (lines, _) = inventory_for(&dir, &p)?;
        assert_eq!(lines[0].status, "damaged");
        assert_eq!(lines[1].status, "verified");
        assert!(seed(&path, &asset, lines[1].found.as_ref().unwrap()).is_err());
        assert_eq!(fs::read(path.join("demo.exe"))?, b"bad");
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}

#[tauri::command]
pub fn smart_launch() -> Option<Value> {
    let mut args = std::env::args().skip(1);
    if args.next()?.as_str() != "--verify-folder" {
        return None;
    }
    let root = args.next()?;
    let repo = repository(&args.next()?).ok()?;
    check_root(Path::new(&root)).ok()?;
    Some(
        json!({"initial":root,"repo":repo,"roots":[],"windows":args.next().as_deref()==Some("--windows-x64")}),
    )
}

#[tauri::command]
pub async fn smart_shortcut(root: String, repo: String, windows: bool) -> Result<(), String> {
    tokio::task::spawn_blocking(move||->Result<()>{
        use std::os::windows::process::CommandExt;
        let dir=PathBuf::from(root);
        check_root(&dir)?;
        let repo=repository(&repo)?;
        let target=std::env::current_exe()?;
        ensure!(!target.parent().unwrap().ends_with("debug")||target.parent().unwrap().join("webview2").is_dir(),"Create the shortcut from the portable app");
        let link=dir.join("Verify and Update.lnk");
        ensure!(link.symlink_metadata().is_err(),"Shortcut already exists");
        let temp=dir.join(format!(".{}.lnk",uuid::Uuid::new_v4()));
        let shell=PathBuf::from(std::env::var_os("SystemRoot").context("Missing Windows directory")?).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let result=std::process::Command::new(shell).creation_flags(0x08000000)
        .args(["-NoProfile","-NonInteractive","-Command",r#"$ErrorActionPreference='Stop';$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:GRA_LINK);$s.TargetPath=$env:GRA_EXE;$s.WorkingDirectory=Split-Path -LiteralPath $env:GRA_EXE;$s.Arguments='--verify-folder '+[char]34+$env:GRA_ROOT+[char]34+' '+$env:GRA_REPO+$env:GRA_POLICY;$s.Save()"#])
        .env("GRA_POLICY",if windows {" --windows-x64"} else {""}).env("GRA_LINK",&temp).env("GRA_ROOT",dir.canonicalize()?.display().to_string().trim_start_matches(r"\\?\").trim_end_matches('\\')).env("GRA_REPO",repo).env("GRA_EXE",target)
        .output()?;
        ensure!(result.status.success(),"Could not create Windows shortcut");
        fs::hard_link(&temp,&link)?;
        fs::remove_file(temp)?;
        Ok(())
    }).await.map_err(|e|e.to_string())?.map_err(|e|e.to_string())
}
