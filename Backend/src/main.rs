#![cfg_attr(not(test), windows_subsystem = "windows")]
use anyhow::{bail, ensure, Context, Result};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{Emitter, Manager};

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Asset {
    name: String,
    url: String,
    size: u64,
    digest: String,
    source: bool,
    selected: bool,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Release {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    direct: bool,
    tag: String,
    date: String,
    pre: bool,
    latest: bool,
    body: String,
    files: Vec<Asset>,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Project {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_info: Option<estimate::Summary>,
    repo: String,
    home: String,
    branch: String,
    releases: Vec<Release>,
    free: u64,
    existing: Vec<String>,
}
fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().into()
}
fn repository(input: &str) -> Result<String> {
    let t = input
        .trim()
        .trim_end_matches('/')
        .trim_start_matches("https://github.com/")
        .trim_end_matches("/releases")
        .trim_end_matches(".git");
    ensure!(
        regex::Regex::new(r"^[\w-]+/[\w.-]+$")?.is_match(t)
            && !matches!(t.split('/').last(), Some("." | "..")),
        "Expected owner/repository"
    );
    Ok(t.into())
}
fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("Codera-Repo-Downloader/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::custom(|a| {
            if a.previous().len() < 8 && official(a.url()) {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .build()?)
}
fn official(u: &Url) -> bool {
    u.scheme() == "https"
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && matches!(
            u.host_str(),
            Some(
                "github.com"
                    | "api.github.com"
                    | "codeload.github.com"
                    | "objects.githubusercontent.com"
                    | "release-assets.githubusercontent.com"
                    | "github-releases.githubusercontent.com"
            )
        )
}
async fn api(c: &Client, key: &str) -> Result<Value> {
    let req = accounts::get(c, &format!("https://api.github.com/repos/{key}")).await?;
    api_request(req, key).await
}
async fn api_request(req: reqwest::RequestBuilder, key: &str) -> Result<Value> {
    accounts::json_request(req, key).await
}
fn segment(tag: &str) -> String {
    let mut u = Url::parse("https://github.com/").unwrap();
    u.path_segments_mut().unwrap().push(tag);
    u.path()[1..].into()
}
mod analysis;
async fn inspect(input: &str, dir: &str) -> Result<Project> {
    analysis::inspect(input, dir, false).await
}
fn safe(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .take(140)
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let t = cleaned.trim_matches([' ', '.']);
    if t.is_empty()
        || regex::Regex::new(r"(?i)^(con|prn|aux|nul|com\d|lpt\d)(\.|$)")
            .unwrap()
            .is_match(t)
    {
        format!("_{t}")
    } else {
        t.into()
    }
}
fn preview_destination(dir: &str) -> Result<(u64, Vec<String>)> {
    let path = Path::new(dir);
    ensure!(path.is_absolute() && !path.components().any(|c| matches!(c, std::path::Component::ParentDir)),
        "Choose an absolute destination using Browse");
    for parent in path.ancestors() {
        match fs::metadata(parent) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            result => ensure!(result.context("Cannot inspect destination. Choose another folder using Browse")?.is_dir(),
                "Destination must be a folder. Choose another using Browse"),
        }
        let free = fs2::available_space(parent).context("Cannot check destination disk space")?;
        let mut existing = Vec::new();
        if parent == path {
            for entry in fs::read_dir(path).context("Cannot read destination folder")? {
                existing.push(entry?.file_name().to_string_lossy().into_owned());
            }
        }
        return Ok((free, existing));
    }
    bail!("Destination drive or share unavailable. Choose another folder using Browse")
}

fn prepare_destination(dir: &str) -> Result<&Path> {
    let path = Path::new(dir);
    ensure!(path.is_absolute() && !path.components().any(|c| matches!(c, std::path::Component::ParentDir)),
        "Choose an absolute destination using Browse");
    fs::create_dir_all(path).context("Cannot create destination. Check drive and permissions or use Browse")?;
    Ok(path)
}

#[test]
fn missing_destination_preview_and_download() -> Result<()> {
    let base = new_dir(&std::env::temp_dir(), "preview-destination")?;
    let path = base.join("DesignCraft").join("جديد");
    let dir = path.to_str().unwrap();
    assert_eq!(preview_destination(dir)?.1.len(), 0);
    assert!(!path.exists());
    let child = new_dir(prepare_destination(dir)?, "agent-reach")?;
    assert_eq!(preview_destination(dir)?.1, vec!["agent-reach"]);
    let file = child.join("test.txt");
    fs::write(&file, "keep")?;
    assert!(preview_destination(file.to_str().unwrap()).is_err());
    assert!(preview_destination("relative").is_err());
    assert!(prepare_destination("").is_err());
    assert_eq!(fs::read_to_string(file)?, "keep");
    fs::remove_dir_all(base)?;
    Ok(())
}

fn new_dir(root: &Path, name: &str) -> Result<PathBuf> {
    ensure!(
        root.is_absolute() && root.is_dir(),
        "Choose an absolute destination"
    );
    for i in 0..10000 {
        let dir = root.join(if i == 0 {
            safe(name)
        } else {
            format!("{} ({i})", safe(name))
        });
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    bail!("Destination conflict")
}
fn put(path: PathBuf, body: &str) -> Result<()> {
    fs::File::create_new(path)?.write_all(body.as_bytes())?;
    Ok(())
}
// Preserve the lowercase, zero-padded encoding used by stored manifests and locks.
fn hex_digest(value: impl AsRef<[u8]>) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let bytes = value.as_ref();
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 15) as usize] as char);
    }
    encoded
}

// digest 0.11 no longer implements std::io::Write. Stream in bounded chunks.
fn digest_reader(reader: &mut impl Read, digest: &mut impl Digest) -> std::io::Result<u64> {
    let mut buffer = vec![0u8; 64 * 1024];
    let mut bytes = 0;
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => return Ok(bytes),
            Ok(n) => {
                digest.update(&buffer[..n]);
                bytes += n as u64;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

fn hash(mut f: impl Read) -> Result<(u64, String)> {
    let mut h = Sha256::new();
    let n = digest_reader(&mut f, &mut h)?;
    Ok((n, crate::hex_digest(h.finalize())))
}
fn verify(path: &Path, a: &Asset) -> Result<String> {
    let (n, d) = hash(fs::File::open(path)?)?;
    ensure!(n > 0 && (a.source || n == a.size), "Incomplete {}", a.name);
    if !a.digest.is_empty() {
        ensure!(
            a.digest.eq_ignore_ascii_case(&format!("sha256:{d}")),
            "Digest mismatch {}",
            a.name
        )
    }
    if a.name.to_lowercase().ends_with(".zip") {
        let mut z = zip::ZipArchive::new(fs::File::open(path)?)?;
        ensure!(!z.is_empty(), "Empty zip");
        for i in 0..z.len() {
            std::io::copy(&mut z.by_index(i)?, &mut std::io::sink())?;
        }
    }
    Ok(d)
}

#[derive(Serialize, Deserialize, Clone)]
struct Job {
    #[serde(default,skip_serializing_if="Option::is_none")]
    hub: Option<hf::Spec>,
    #[serde(default)]
    project_name: String,
    #[serde(default)]
    eco: bool,
    #[serde(default)]
    html: bool,
    batch: String,
    id: String,
    dir: String,
    repo: String,
    home: String,
    branch: String,
    name: String,
    r: Release,
    engine: String,
    speed: u64,
    parallel: usize,
    #[serde(default)]
    lanes: usize,
    #[serde(default)]
    flat: bool,
    docs: bool,
    links: bool,
    ar: bool,
}
#[derive(Default)]
struct Control(std::sync::Mutex<std::collections::HashMap<String, String>>);
fn status(app: &tauri::AppHandle, id: &str) -> String {
    app.state::<Control>()
        .0
        .lock()
        .unwrap()
        .get(id)
        .cloned()
        .unwrap_or_default()
}
#[tauri::command]
fn control(app: tauri::AppHandle, id: String, action: String) {
    app.state::<Control>().0.lock().unwrap().insert(id, action);
}
async fn ready(app: &tauri::AppHandle, id: &str) -> Result<()> {
    loop {
        match status(app, id).as_str() {
            "pause" => tokio::time::sleep(Duration::from_millis(300)).await,
            "cancel" => bail!("Cancelled"),
            _ => return Ok(()),
        }
    }
}
mod flat;
mod format;
mod metrics;
mod organize;
mod removal;
mod repo_sync;
mod estimate;
mod transfer;
use removal::remove_record;
use transfer::fetch;
fn inventory(folder: &Path) -> Result<std::collections::BTreeMap<String, String>> {
    let mut map = std::collections::BTreeMap::new();
    for f in fs::read_dir(folder)? {
        let f = f?;
        ensure!(f.file_type()?.is_file(), "Unexpected entry");
        map.insert(
            f.file_name().to_string_lossy().into_owned(),
            hash(fs::File::open(f.path())?)?.1,
        );
    }
    Ok(map)
}
fn audit_zip(path: &Path) -> Result<std::collections::BTreeMap<String, String>> {
    if archives::special(path) {
        return archives::audit(path);
    }
    let mut z = zip::ZipArchive::new(fs::File::open(path)?)?;
    let mut map = std::collections::BTreeMap::new();
    for i in 0..z.len() {
        let mut entry = z.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .enclosed_name()
            .context("Unsafe path")?
            .file_name()
            .context("Missing name")?
            .to_string_lossy()
            .into_owned();
        ensure!(
            map.insert(name, hash(&mut entry)?.1).is_none(),
            "Duplicate zip entry"
        )
    }
    ensure!(!map.is_empty(), "Empty archive");
    Ok(map)
}
// Deflate may expand incompressible input beyond the classic ZIP size field.
fn needs_zip64(size: u64, stored: bool) -> bool {
    size >= u32::MAX as u64 || (!stored && size >= 1 << 31)
}

fn pack(
    folder: &Path,
    engine: &str,
    eco: bool,
    flat: bool,
    expected: &std::collections::BTreeMap<String, String>,
    temp: &Path,
) -> Result<PathBuf> {
    let map = expected.clone();
    let entries = fs::read_dir(folder)?.collect::<std::io::Result<Vec<_>>>()?;
    ensure!(
        entries.len() == map.len()
            && entries
                .iter()
                .all(|e| e.file_type().is_ok_and(|t| t.is_file())
                    && map.contains_key(e.file_name().to_string_lossy().as_ref())),
        "Unexpected file or modification"
    );
    // The archive is still hashed against the verified inputs before publication.
    let name = folder.file_name().unwrap().to_string_lossy();
    let parent = folder.parent().unwrap();
    let ext = archives::extension(engine);
    let target = parent.join(format!("{name}.{ext}"));
    ensure!(!target.exists(), "Archive exists");
    ensure!(!temp.try_exists()? && !temp.is_symlink(), "Archive staging conflict");
    let _cleanup = archives::PartialArchive(temp.to_path_buf());
    if archives::special(&temp) {
        archives::create(&temp, folder, &map, flat, eco)?;
    } else if engine == "zip" {
        let mut z = zip::ZipWriter::new(std::io::BufWriter::with_capacity(
            262144,
            fs::File::create_new(&temp)?,
        ));
        for key in map.keys() {
            let mut src = fs::File::open(folder.join(key))?;
            let size = src.metadata()?.len();
            let stored = archives::store_file(key, &mut src, size)?;
            let mut src = archives::buffered(src);
            let options = zip::write::SimpleFileOptions::default()
                .large_file(needs_zip64(size, stored));
            z.start_file(
                if flat {
                    key.clone()
                } else {
                    format!("{name}/{key}")
                },
                if stored {
                    options.compression_method(zip::CompressionMethod::Stored)
                } else {
                    options
                        .compression_method(zip::CompressionMethod::Deflated)
                        .compression_level(Some(if eco { 1 } else { 6 }))
                },
            )?;
            std::io::copy(&mut src, &mut z)?;
        }
        let mut writer = z.finish()?;
        writer.flush()?;
        writer.get_ref().sync_all()?;
    } else {
        use std::os::windows::process::CommandExt;
        let rar = engine == "winrar";
        let exe = PathBuf::from(std::env::var("ProgramFiles")?).join(if rar {
            "WinRAR/WinRAR.exe"
        } else {
            "7-Zip/7z.exe"
        });
        ensure!(exe.is_file(), "Missing {}", exe.display());
        let mut cmd = std::process::Command::new(exe);
        cmd.creation_flags(0x08000000).current_dir(parent);
        let stage = if rar {
            let stage = new_dir(parent, &format!(".{}", uuid::Uuid::new_v4()))?;
            let copy = stage.join(folder.file_name().unwrap());
            fs::create_dir(&copy)?;
            for key in map.keys() {
                fs::copy(folder.join(key), copy.join(key))?;
            }
            cmd.current_dir(&stage);
            Some((stage, copy))
        } else {
            None
        };
        if rar {
            cmd.args([
                "a",
                "-cfg-",
                "-afzip",
                if eco { "-m1" } else { "-m5" },
                "-r",
                "-ibck",
                "-y",
            ]);
        } else {
            cmd.args([
                "a",
                "-tzip",
                if eco { "-mx=1" } else { "-mx=9" },
                if eco { "-mmt=1" } else { "-mmt=on" },
                "-y",
            ]);
        }
        if flat {
            cmd.current_dir(
                stage
                    .as_ref()
                    .map(|(_, copy)| copy.as_path())
                    .unwrap_or(folder),
            );
        }
        ensure!(
            cmd.arg(&temp)
                .arg("--")
                .arg(if flat {
                    PathBuf::from("*")
                } else {
                    Path::new(".").join(folder.file_name().unwrap())
                })
                .status()?
                .success(),
            "Compression failed"
        );
        if let Some((stage, copy)) = stage {
            for key in map.keys() {
                let p = copy.join(key);
                if p.exists() {
                    fs::remove_file(p)?
                }
            }
            if copy.exists() {
                fs::remove_dir(copy)?
            }
            fs::remove_dir(stage)?
        }
    }
    ensure!(audit_zip(&temp)? == map, "Zip contents mismatch");
    ensure!(!target.exists(), "Archive conflict");
    fs::rename(temp, &target)?;
    packing::cleanup(folder, &map)?;
    Ok(target)
}
fn database(app: &tauri::AppHandle) -> Result<rusqlite::Connection> {
    let test_db = std::env::var_os("ARCHIVIST_TEST_DB");
    let dir = if smoke_mode() || test_db.is_some() {
        // Only an explicit absolute debug path survives a Run-Dev session.
        test_db.map(PathBuf::from)
            .filter(|p| cfg!(debug_assertions) && !smoke_mode() && p.is_absolute())
            .unwrap_or_else(|| std::env::temp_dir().join("Smoke"))
    } else {
        app.path().app_local_data_dir()?
    };
    fs::create_dir_all(&dir)?;
    open_library(&dir.join("library.sqlite"))
}

fn open_library(path: &Path) -> Result<rusqlite::Connection> {
    let db = rusqlite::Connection::open(path)?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS history(id TEXT PRIMARY KEY,body TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS hub_roots(root TEXT PRIMARY KEY COLLATE NOCASE,body TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS organize_journal(id TEXT PRIMARY KEY,body TEXT NOT NULL);",
    )?;
    Ok(db)
}
fn save(app: &tauri::AppHandle, id: &str, data: &Value) -> Result<()> {
    database(app)?.execute(
        "INSERT OR REPLACE INTO history VALUES(?1,?2)",
        [id, &data.to_string()],
    )?;
    Ok(())
}
#[tauri::command]
fn history(app: tauri::AppHandle) -> Result<Vec<Value>, String> {
    (|| -> Result<_> {
        let db = database(&app)?;
        let mut stmt = db.prepare("SELECT body FROM history ORDER BY rowid DESC")?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows
            .into_iter()
            .map(|row| serde_json::from_str(&row))
            .collect::<Result<Vec<_>, _>>()?)
    })()
    .map_err(|e| e.to_string())
}
fn shortcut(dir: &Path, name: &str, url: &str) -> Result<()> {
    let u = Url::parse(url)?;
    ensure!(matches!(u.scheme(), "https" | "http"), "Invalid shortcut");
    put(
        dir.join(name),
        &format!("[InternetShortcut]\r\nURL={u}\r\n"),
    )
}

fn generated(
    dir: &Path,
    name: &str,
    body: &str,
    map: &mut std::collections::BTreeMap<String, String>,
) -> Result<()> {
    let path = dir.join(name);
    ensure!(!path.is_symlink(), "Unsafe document");
    // A restarted job must accept its previously generated timestamp, without
    // trusting changed notes, links or file metadata.
    let saved;
    let body = if name == "Release.html" && path.exists() {
        saved = fs::read_to_string(&path)?;
        let without_time = |s: &str| {
            s.split_once("Saved at ").and_then(|(head, tail)| {
                tail.split_once(" UTC</small>")
                    .map(|(_, end)| format!("{head}{end}"))
            })
        };
        ensure!(
            without_time(body).is_some() && without_time(&saved) == without_time(body),
            "Document conflict: {name}"
        );
        &saved
    } else {
        body
    };
    let d = hash(body.as_bytes())?.1;
    if path.exists() {
        ensure!(
            hash(fs::File::open(path)?)?.1 == d,
            "Document conflict: {name}"
        )
    } else {
        put(path, body)?
    }
    ensure!(map.insert(name.into(), d).is_none(), "Duplicate document");
    Ok(())
}
async fn download_release(
    app: &tauri::AppHandle,
    j: &Job,
    root: &Path,
    folder: &Path,
    row: &mut Value,
    tracker: &std::sync::Arc<metrics::JobTracker>,
) -> Result<Value> {
    if let Some(saved) = row.get("packing") {
        let checkpoint: packing::Checkpoint = serde_json::from_value(saved.clone())?;
        app.emit("phase", json!({"id":j.id,"phase":"packing"}))?;
        let _proc = tracker.begin_processing();
        return checkpoint.run(app, j, folder, true).await;
    }
    let r = &j.r;
    let repo = repository(&j.repo)?;
    let url = format!("https://github.com/{repo}");
    let c = client()?;
    let mut names = std::collections::HashSet::new();
    ensure!((1..=6).contains(&j.parallel), "Choose 1–6 downloads");
    ensure!(
        matches!(
            j.engine.as_str(),
            "zip" | "none" | "7zip" | "winrar" | "7z" | "tar.gz" | "tar.xz"
        ),
        "Unknown engine"
    );
    let selected: Vec<_> = r.files.iter().filter(|a| a.selected).collect();
    ensure!(!selected.is_empty(), "No files selected");
    for a in &selected {
        ensure!(safe(&a.name) == a.name, "Invalid filename")
    }
    let total: u64 = selected
        .iter()
        .map(|a| {
            a.size.saturating_sub(
                folder
                    .join(&a.name)
                    .metadata()
                    .or_else(|_| folder.join(format!(".{}.partial", a.name)).metadata())
                    .map(|v| v.len())
                    .unwrap_or_default(),
            )
        })
        .sum();
    let archive_bytes: u64 = selected.iter().map(|a| a.size).sum();
    ensure!(
        fs2::available_space(&folder)?
            >= total.saturating_add(archive_bytes.saturating_mul(match j.engine.as_str() {
                "none" if !j.flat => 0,
                "winrar" => 2,
                _ => 1,
            })),
        "Insufficient space"
    );
    for a in &selected {
        ensure!(
            safe(&a.name) == a.name
                && names.insert(a.name.to_lowercase())
                && !a.name.to_lowercase().ends_with(".partial"),
            "Invalid or duplicate filename: {}",
            a.name
        )
    }
    if j.html {
        ensure!(!names.contains("release.html"), "Release.html conflict")
    }
    if j.docs {
        for doc in [
            "manifest.json".to_owned(),
            "checksums.sha256".into(),
            format!("release-{}.md", safe(format::display_tag(&r.tag)).to_lowercase()),
        ] {
            ensure!(!names.contains(&doc), "Document name conflict: {doc}")
        }
    }
    if j.links {
        ensure!(
            !names.contains("release-page.url"),
            "Shortcut name conflict"
        )
    }
    let mut map = std::collections::BTreeMap::new();
    let mut bytes = 0u64;
    let mut checks = String::new();
    let snapshot = r.tag == "no-published-release";
    let page = if snapshot {
        url.clone()
    } else {
        format!("{url}/releases/tag/{}", segment(&r.tag))
    };
    let sha = if r.direct || !j.docs {
        "Unavailable".into()
    } else if snapshot {
        r.files[0].url.split('/').last().unwrap().into()
    } else if accounts::skip_optional_request() {
        "Unavailable".into()
    } else {
        tokio::time::timeout(
            Duration::from_secs(6),
            api(&c, &format!("{repo}/commits/{}", segment(&r.tag))),
        )
        .await
        .ok()
        .and_then(Result::ok)
        .map(|v| s(&v, "sha"))
        .unwrap_or_else(|| "Unavailable".into())
    };
    ready(app, &j.id).await?;
    let kind = if r.direct {
        "Direct asset"
    } else if snapshot {
        "Snapshot"
    } else if r.pre {
        "Pre-release"
    } else {
        "Stable"
    };
    let mut report = format!(
        "# {repo} · {}\n\n[{kind}]({page}) · {} · {sha}\n\n",
        format::display_tag(&r.tag), r.date
    );
    if !root.join("Official-Website.url").exists() && j.links {
        report.push_str(if j.ar {
            "لم يتوفر موقع رسمي في بيانات المستودع.\n\n"
        } else {
            "Official website not available in repository metadata.\n\n"
        })
    }
    report.push_str(if j.ar {
        "## الملفات ونتائج التحقق\n\n| الملف | الحجم بالبايت | البصمة | التحقق |\n"
    } else {
        "## Files and verification\n\n| File | Bytes | SHA-256 | Verification |\n"
    });
    report.push_str("|:---:|:---:|:---:|:---:|\n");
    let width = j
        .parallel
        .min(selected.len())
        .min(if j.lanes == 0 { 6 } else { j.lanes });
    let lanes = (j.lanes.clamp(1, 6) / width).max(1);
    let limit = if j.speed == 0 {
        0
    } else {
        j.speed.saturating_mul(1024) / width as u64
    };
    let mut tasks = tokio::task::JoinSet::new();
    let mut pending = selected.iter();
    let mut errors = Vec::new();
    let mut verified = std::collections::BTreeMap::new();
    loop {
        while tasks.len() < width {
            if status(app, &j.id) == "cancel" {
                // Wait for any other writers and blocking verifiers before removal.
                break;
            }
            let Some(a) = pending.next() else { break };
            let (app, c, j, a, path, tr) = (
                app.clone(),
                c.clone(),
                j.clone(),
                (*a).clone(),
                folder.join(&a.name),
                tracker.clone(),
            );
            tasks.spawn(accounts::SESSION.scope(accounts::identity()?, async move{let d=fetch(&app,&c,&j,&a,&path,lanes,limit,Some(tr)).await.map_err(|e|{
 let _=app.emit("progress",json!({"id":j.id,"file":a.name,"state":"failed","rate":0,"wait":0,"size":a.size,"done":0}));e})?;Ok::<_,anyhow::Error>((a,d,path.metadata()?.len()))}));
        }
        let Some(x) = tasks.join_next().await else {
            break;
        };
        let (a, d, n) = match x? {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{e:#}"));
                continue;
            }
        };
        bytes += n;
        row["written"][&a.name] = json!(d);
        verified.insert(a.name.clone(), (a, d, n));
    }
    ensure!(status(app, &j.id) != "cancel", "Cancelled");
    ensure!(errors.is_empty(), "{}", errors.join(" · "));
    for (_, (a, d, n)) in verified {
        let proof = if a.source {
            "Generated source · local hash"
        } else if a.digest.is_empty() {
            "Size · local hash"
        } else {
            "GitHub SHA-256"
        };
        report += &format!("| {} | {n} | {d} | {proof} |\n", a.name);
        checks += &format!("{d}  {}\n", a.name);
        map.insert(a.name, d);
    }
    ready(app, &j.id).await?;
    if j.html {
        generated(
            folder,
            "Release.html",
            &repository::release_html(&repo, r),
            &mut map,
        )?;
    }
    if j.docs {
        report += if j.ar {
            "\n## الملفات المستبعدة\n"
        } else {
            "\n## Excluded files\n"
        };
        for a in r.files.iter().filter(|a| !a.selected) {
            report += &format!("- {} · selection\n", a.name)
        }
        let platforms = [
            "windows",
            "linux",
            "macos",
            "android",
            "darwin",
            "x64",
            "x86",
            "amd64",
            "arm64",
            "aarch64",
            "universal",
        ];
        let visible = platforms
            .into_iter()
            .filter(|p| r.files.iter().any(|a| a.name.to_lowercase().contains(p)))
            .collect::<Vec<_>>();
        report += &format!(
            "\n## Platform markers in filenames\n\n{}\n",
            visible.join(", ")
        );
        let changes: Vec<_> = r
            .body
            .lines()
            .filter(|l| l.starts_with("- ") || l.starts_with("* "))
            .collect();
        let people = regex::Regex::new(r"@[A-Za-z0-9-]+")?
            .find_iter(&r.body)
            .map(|m| m.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        report += &format!(
            "\n## Summary\n\n{} list items · Mentions: {}\n\n{}\n\n## Official notes\n\n{}",
            changes.len(),
            people.into_iter().collect::<Vec<_>>().join(", "),
            changes.join("\n\n"),
            r.body
        );
        if let Some(link) = r
            .body
            .split_whitespace()
            .find(|v| v.starts_with(&format!("{url}/compare/")))
        {
            report += &format!(
                "\n\n[Compare]({})\n",
                link.trim_end_matches([')', ']', '>'])
            )
        }
        generated(
            &folder,
            &format!("RELEASE-{}.md", safe(format::display_tag(&r.tag))),
            &report,
            &mut map,
        )?;
        generated(&folder, "Checksums.sha256", &checks, &mut map)?;
        let mut info = serde_json::to_value(j)?;
        info["dir"] = json!("");
        info["pattern"] = Value::Null;
        let manifest = serde_json::to_string_pretty(
            &json!({"repository":repo,"job":info,"sha":sha,"hashes":map,"bytes":bytes,"count":selected.len()}),
        )?;
        generated(&folder, "Manifest.json", &manifest, &mut map)?;
    }
    if j.links && !snapshot {
        generated(
            &folder,
            "Release-Page.url",
            &format!("[InternetShortcut]\r\nURL={page}\r\n"),
            &mut map,
        )?
    }
    row["written"] = json!(map);
    ready(app, &j.id).await?;
    app.emit("phase", json!({"id":j.id,"phase":"packing"}))?;
    let _proc = tracker.begin_processing();
    let flat = j.flat;
    if flat || j.engine != "none" {
        // Source snapshots can have no declared size until the download completes.
        let needed = bytes.saturating_mul(if j.engine == "winrar" { 2 } else { 1 });
        ensure!(fs2::available_space(folder)? >= needed, "Insufficient space");
    }
    if flat && j.engine == "none" {
        let dir = folder.to_path_buf();
        let hashes = tokio::task::spawn_blocking(move || flat::publish(&dir, &map)).await??;
        return Ok(
            json!({"path":root,"flat":true,"hashes":hashes,"bytes":bytes,"count":selected.len(),"kind":kind}),
        );
    }
    if j.engine == "none" {
        return Ok(json!({"path":folder,"hashes":map,"bytes":bytes,"count":selected.len(),"kind":kind}));
    }
    let checkpoint = packing::Checkpoint::new(map, bytes, selected.len(), kind);
    checkpoint.check_new(folder, &j.engine)?;
    row["packing"] = serde_json::to_value(&checkpoint)?;
    row["summary"] = json!(tracker.finalize("active"));
    save(app, &j.id, row)?;
    checkpoint.run(app, j, folder, false).await
}
async fn process(app: &tauri::AppHandle, j: &Job) -> Result<Value> {
    let repo = repository(&j.repo)?;
    ensure!(
        Path::new(&j.dir).is_absolute(),
        "Absolute destination required"
    );
    let url = format!("https://github.com/{repo}");
    let r = &j.r;
    let all = {
        let db = database(app)?;
        let mut query=db.prepare("SELECT body FROM history WHERE id=?1 OR rowid=(SELECT rowid FROM history WHERE json_extract(body,'$.job.batch')=?2 ORDER BY rowid DESC LIMIT 1)")?;
        let records = query
            .query_map([&j.id, &j.batch], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        records
            .iter()
            .map(|v| serde_json::from_str::<Value>(v))
            .collect::<Result<Vec<_>, _>>()?
    };
    let previous = all.iter().find(|v| v["job"]["id"] == j.id);
    let batch = all.iter().filter(|v| v["job"]["batch"] == j.batch)
        .max_by_key(|v| v["time"].as_u64().unwrap_or_default());
    let root = if let Some(row) = batch {
        PathBuf::from(s(row, "root"))
    } else {
        let label = if j.project_name.trim().is_empty() {
            repo.rsplit('/').next().unwrap()
        } else {
            j.project_name.trim()
        };
        let root = new_dir(prepare_destination(&j.dir)?, label)?;
        if j.docs {
            put(root.join("SOURCE-CLONE.md"),&format!("# {repo}\n\n## HTTPS\n\n`git clone {url}.git`\n\n## SSH\n\n`git clone git@github.com:{repo}.git`\n\n## GitHub CLI\n\n`gh repo clone {repo}`\n"))?;
            put(root.join("README.md"),&format!("# {repo}\n\n| Tag | Published UTC | Type | Files | Bytes | Result |\n|:---:|:---:|:---:|:---:|:---:|:---:|\n"))?;
        }
        if j.links {
            shortcut(&root, "GitHub-Repository.url", &url)?;
            if let Ok(u) = Url::parse(&j.home) {
                if matches!(u.scheme(), "http" | "https") && u.host().is_some() {
                    shortcut(&root, "Official-Website.url", &j.home)?
                }
            }
        }
        root
    };
    let folder = if let Some(v) = previous {
        ensure!(v["state"] != "done", "Already complete");
        PathBuf::from(s(v, "folder"))
    } else {
        new_dir(&root, &j.name)?
    };
    let checkpoint = previous.filter(|v| v.get("packing").is_some());
    if let Some(saved) = checkpoint {
        ensure!(
            saved["job"] == serde_json::to_value(j)? && j.engine != "none",
            "Archive checkpoint belongs to a different job"
        );
    }
    ensure!(
        root.parent() == Some(Path::new(&j.dir))
            && !root.is_symlink()
            && (folder.is_dir() || checkpoint.is_some())
            && folder.parent() == Some(root.as_path())
            && !folder.is_symlink(),
        "Invalid workspace"
    );
    app.emit("workspace", json!({"id":j.id,"folder":folder}))?;
    let mut row = json!({"job":j,"root":root,"folder":folder,"state":"active","time":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs()});
    if previous.is_some_and(|v|v["smart"]==true) { row["smart"]=json!(true); }
    row["projectFiles"] = match batch {
        Some(saved) => saved["projectFiles"].clone(),
        None => json!(removal::created_files(&root, j)),
    };
    if let Some(saved) = previous {
        row["written"] = saved["written"].clone();
    }
    if let Some(saved) = checkpoint {
        row["packing"] = saved["packing"].clone();
    }
    let tracker = metrics::JobTracker::start(previous.and_then(|v| v.get("summary")), false);
    save(app, &j.id, &row)?;
    let result = match accounts::identity() {
        Ok(login) => accounts::SESSION.scope(login, download_release(app, j, &root, &folder, &mut row, &tracker)).await,
        Err(e) => Err(e),
    };
    let outcome = match &result {
        Ok(data) => {
            if let Some(fields) = row.as_object_mut() {
                fields.remove("packing");
                fields.remove("written");
            }
            row["state"] = json!("done");
            row["result"] = data.clone();
            "done"
        }
        Err(e) => {
            let st = if status(app, &j.id) == "cancel" {
                "cancelled"
            } else {
                "failed"
            };
            row["state"] = json!(st);
            row["error"] = json!(e.to_string());
            st
        }
    };
    let summary = tracker.finalize(outcome);
    row["summary"] = json!(summary);
    save(app, &j.id, &row)?;
    if j.docs && row["smart"] != true {
        let message = if result.is_ok() {
            "Verified locally".into()
        } else {
            s(&row, "error")
        };
        let data = &row["result"];
        let link = if data["flat"] == true {
            ".".into()
        } else {
            Path::new(data["path"].as_str().unwrap_or(""))
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        };
        let dtag = format::display_tag(&r.tag);
        let size_label = data["bytes"].as_u64().map(format::bytes).unwrap_or_else(|| "—".into());
        let avg_label = summary.avg_speed_bps.map(format::rate).unwrap_or_else(|| "—".into());
        let readme = format!(
            "| [{}](<{}>) | {} | {} | {} | {} | {} |",
            dtag, link, r.date, s(data, "kind"), data["count"], size_label, message
        );
        let report = format!(
            "\n- {} · {} · {} · {} · {} / {} · {}",
            dtag,
            message,
            size_label,
            format::duration_ms(summary.total_ms),
            format::duration_ms(summary.transfer_ms),
            avg_label,
            data["path"]
        );
        removal::append_report(&root, &mut row, "README.md", &readme)?;
        removal::append_report(&root, &mut row, "Download-Report.md", &report)?;
        save(app, &j.id, &row)?;
    }
    result
}
#[tauri::command]
async fn analyze(repo: String, dir: String, latest_only: Option<bool>) -> Result<Project, String> {
    if repo.contains("/releases/download/") {
        return direct::inspect_asset(repo.trim(), &dir).await.map_err(|e| format!("{e:#}"));
    }
    // A manual preview must not trap the UI behind an hour-long quota wait.
    // Downloads and scheduled background tasks retain their automatic retries.
    let owner = accounts::identity().map_err(|e| e.to_string())?;
    let work = accounts::MANUAL_PREVIEW.scope((),
        analysis::inspect(&repo, &dir, latest_only.unwrap_or(false)),
    );
    tokio::pin!(work);
    loop {
        tokio::select! {
            result = &mut work => return result.map_err(|e| format!("{e:#}")),
            _ = tokio::time::sleep(Duration::from_millis(500)) => {
                if accounts::identity().as_ref().ok() != Some(&owner) {
                    return Err("Account changed. Analyze the repository again.".into());
                }
                if let Some(until) = accounts::long_wait() {
                    return Err(format!("quota-until:{until}"));
                }
            }
        }
    }
}
#[tauri::command]
async fn run_job(app: tauri::AppHandle, job: Job, source_estimate: Option<u64>) -> Result<Value, String> {
    let _guard = removal::Guard::acquire(&app, &job.id).map_err(|e| e.to_string())?;
    if let Some(n) = source_estimate.filter(|n| *n > 0 && job.r.tag == "no-published-release") {
        estimate::remember(&job.batch, n);
    }
    let result = providers::run(&app, &job).await;
    app.state::<Control>().0.lock().unwrap().remove(&job.id);
    result.map_err(|e| format!("{e:#}"))
}
#[tauri::command]
async fn audit(app: tauri::AppHandle, id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<String> {
        let _guard = removal::Guard::acquire(&app, &id)?;
        let body: String =
            database(&app)?.query_row("SELECT body FROM history WHERE id=?1", [id], |row| {
                row.get(0)
            })?;
        maintenance::verify_row(&serde_json::from_str(&body)?)?;
        Ok("Verified".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn smoke_done(app: tauri::AppHandle, ok: bool) {
    if std::env::args().any(|x| x == "--smoke-test") {
        app.exit(if ok { 0 } else { 2 })
    }
}
#[tauri::command]
fn smoke_mode() -> bool {
    std::env::args().any(|x| x == "--smoke-test")
}
#[tauri::command]
fn shutdown_after_queue() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let path = std::env::var("SystemRoot").map_err(|e| e.to_string())?;
    let status = std::process::Command::new(PathBuf::from(path).join("System32/shutdown.exe"))
        .creation_flags(0x08000000)
        .args(["/s", "/t", "0"])
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Shutdown failed".into());
    }
    Ok(())
}
#[tauri::command]
async fn reindex(app: tauri::AppHandle, root: String) -> Result<usize, String> {
    catalog::reindex(app, root).await
}

mod accounts;
mod catalog;
mod smart;
mod archives;
mod packing;
mod cli;
mod developer;
mod direct;
mod maintenance;
mod repository;
mod hub;
#[path="providers/huggingface/mod.rs"]
mod hf;
#[path="core/providers.rs"]
mod providers;
mod watch;
mod webview;
#[cfg(feature = "portable")]
mod portable;
fn main() {
    #[cfg(feature = "portable")]
    match portable::prepare() {
        Ok(path) => std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", path),
        Err(e) => webview::startup_error(format!("{e:#}")),
    }
    #[cfg(not(feature = "portable"))]
    webview::configure();
    if smoke_mode() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(45));
            std::process::exit(4)
        });
    }

    tauri::Builder::default()
        .manage(Control::default())
        .manage(removal::Active::default())
        .setup(|app| {
            if !smoke_mode() { accounts::start_renewal(); }
            if app.config().plugins.0.contains_key("updater") {
                app.handle()
                    .plugin(tauri_plugin_updater::Builder::new().build())?;
            }
            let args: Vec<_> = std::env::args().collect();
            if matches!(
                args.get(1).map(String::as_str),
                Some(
                    "--archive-source"
                        | "--archive-latest"
                        | "--archive-all"
                        | "--backup"
                        | "--backup-owner"
                )
            ) {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    match cli::run(handle.clone(), args).await {
                        Ok(()) => handle.exit(0),
                        Err(e) => {
                            eprintln!("{e:#}");
                            handle.exit(1)
                        }
                    }
                });
            } else {
                let window =
                    tauri::WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
                        .build()?;
                if !smoke_mode() {
                    window.show()?
                }
            }
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            hf::hub_api, providers::migrate_hub,
            repo_sync::open_folder, repo_sync::repo_verify, repo_sync::repo_diff,
            repo_sync::repo_backup_before_replace, repo_sync::repo_link_folder,
            organize::organize_preview, organize::organize_apply,
            organize::organize_pending, organize::organize_recover,
            smart::smart_launch, smart::smart_shortcut, smart::smart_scan, smart::smart_apply, smart::smart_origin,
            catalog::catalog_change,
            accounts::account,
            accounts::limits,
            accounts::oauth,
            watch::watch_notify,
            watch::watch_compare,
            watch::watch_website,
            repository::catalog,
            repository::refs,
            repository::backup,
            repository::stop_backup,
            maintenance::report,
            maintenance::audit_library,
            maintenance::recover_queue,
            developer::github,
            analyze,
            run_job,
            remove_record,
            history,
            audit,
            control,
            smoke_done,
            smoke_mode,
            reindex,
            shutdown_after_queue
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| webview::startup_error(e))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(safe("CON.zip"), "_CON.zip");
        assert_eq!(safe("v1/2"), "v1_2");
        assert!(repository("https://github.com/user/repo/releases").is_ok());
        assert!(repository("https://evil.com/u/r").is_err());
    }
    #[test]
    fn roundtrip() -> Result<()> {
        for engine in ["zip", "7zip", "winrar", "7z", "tar.gz", "tar.xz"] {
            if matches!(engine, "winrar" | "7zip")
                && !PathBuf::from(std::env::var("ProgramFiles")?)
                    .join(if engine == "winrar" {
                        "WinRAR/WinRAR.exe"
                    } else {
                        "7-Zip/7z.exe"
                    })
                    .exists()
            {
                continue;
            }
            for flat in [true, false] {
                let dir = new_dir(&std::env::temp_dir(), "اختبار ١")?;
                let folder = new_dir(&dir, "demo v1")?;
                put(folder.join("a.txt"), "Hello")?;
                put(folder.join("packed.zip"), "compressed input")?;
                let expected = inventory(&folder)?;
                let temp = dir.join(format!(".stage.{}", archives::extension(engine)));
                let output = pack(&folder, engine, true, flat, &expected, &temp).context(engine)?;
                assert_eq!(audit_zip(&output)?, expected);
                assert_eq!(
                    if archives::special(&output) {
                        archives::inspect(&output)?.2
                    } else {
                        zip::ZipArchive::new(fs::File::open(&output)?)?
                            .file_names()
                            .any(|n| n.is_ok_and(|name| name == "a.txt"))
                    },
                    flat
                );
                fs::remove_file(output).context("remove output")?;
                fs::remove_dir(dir).context("remove test dir")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod validation {
    use super::*;
    #[test]
    fn bundled_sqlite_reopens_existing_history() -> Result<()> {
        assert!(rusqlite::version_number() >= 3_054_000, "Outdated bundled SQLite");
        let root = new_dir(&std::env::temp_dir(), "history-upgrade")?;
        let path = root.join("library.sqlite");
        let result = (|| -> Result<()> {
            {
                let db = rusqlite::Connection::open(&path)?;
                db.execute_batch("CREATE TABLE history(id TEXT PRIMARY KEY,body TEXT NOT NULL);")?;
                db.execute("INSERT INTO history VALUES(?1,?2)", ["old", r#"{"job":{"batch":"دفعة"}}"#])?;
            }
            {
                let mut db = open_library(&path)?;
                let tx = db.transaction()?;
                let batch: String = tx.query_row(
                    "SELECT json_extract(body,'$.job.batch') FROM history WHERE id='old'",
                    [], |r| r.get(0),
                )?;
                assert_eq!(batch, "دفعة");
                tx.execute("INSERT INTO history VALUES('new','{}')", [])?;
                tx.commit()?;
            }
            let db = open_library(&path)?;
            assert_eq!(db.query_row("SELECT count(*) FROM history", [], |r| r.get::<_, i64>(0))?, 2);
            assert_eq!(db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))?, "ok");
            Ok(())
        })();
        fs::remove_dir_all(root)?;
        result
    }

    #[test]
    fn conflicts_and_tampering() -> Result<()> {
        let base = new_dir(&std::env::temp_dir(), "Validation")?;
        let one = new_dir(&base, "Project")?;
        let two = new_dir(&base, "Project")?;
        assert_ne!(one, two);
        let path = one.join("demo.bin");
        put(path.clone(), "abc")?;
        let mut asset = Asset {
            name: "demo.bin".into(),
            size: 3,
            source: false,
            digest: "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
                .into(),
            url: String::new(),
            selected: true,
        };
        assert!(verify(&path, &asset).is_ok());
        asset.size = 4;
        assert!(verify(&path, &asset).is_err());
        asset.size = 3;
        asset.digest = "sha256:bad".into();
        assert!(verify(&path, &asset).is_err());
        assert!(pack(&one, "zip", false, false, &Default::default(), &base.join(".temp.zip")).is_err());
        assert!(path.exists());
        fs::remove_file(path)?;
        fs::remove_dir(one)?;
        fs::remove_dir(two)?;
        fs::remove_dir(base)?;
        Ok(())
    }
    #[tokio::test]
    #[ignore = "Requires public GitHub access"]
    async fn github_missing_destination() -> Result<()> {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()).join("DesignCraft");
        let plan = analyze("https://github.com/Panniantong/agent-reach".into(),
            dir.to_string_lossy().into_owned(), Some(false)).await.map_err(anyhow::Error::msg)?;
        assert!(!plan.releases.is_empty() && plan.existing.is_empty() && !dir.exists());
        Ok(())
    }

    #[tokio::test]
    #[ignore = "Requires public GitHub access"]
    async fn github_snapshot() -> Result<()> {
        let dir = std::env::temp_dir();
        let plan = inspect("octocat/Hello-World", dir.to_str().unwrap()).await?;
        let r = plan.releases.first().context("Missing result")?;
        let a = r.files.iter().find(|a| a.source).context("Missing ZIP")?;
        // Use the same API-origin credential boundary as the downloader.
        let req = accounts::get(&client()?, &a.url).await?;
        let resp = accounts::send(req).await?.error_for_status()?;
        let bytes = resp.bytes().await?;
        ensure!(bytes.len() < 5_000_000, "Unexpected size");
        let path = dir.join(format!("{}.zip", uuid::Uuid::new_v4()));
        fs::File::create_new(&path)?.write_all(&bytes)?;
        let result = verify(&path, a);
        fs::remove_file(path)?;
        result?;
        Ok(())
    }
}
