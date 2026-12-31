//! Local GitHub archives. Metadata and Markdown are rendered as inert text.
use super::*;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    process::Stdio,
    sync::{LazyLock, Mutex},
};
use tokio::{process::Command, sync::oneshot};

async fn get_json(c: &Client, key: &str) -> Result<Value> {
    let request = accounts::get(c, &format!("https://api.github.com/{key}")).await?;
    accounts::json_request(request, key).await
}

async fn list(c: &Client, key: &str) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    let sep = if key.contains('?') { '&' } else { '?' };
    for page in 1.. {
        let rows = get_json(c, &format!("{key}{sep}per_page=100&page={page}")).await?;
        let Value::Array(rows) = rows else {
            bail!("Expected a GitHub list")
        };
        let last = rows.len() < 100;
        all.extend(rows);
        if last {
            break;
        }
    }
    Ok(all)
}

pub(crate) async fn repositories(owners: &str) -> Result<Vec<String>> {
    let c = client()?;
    let mut result = std::collections::BTreeSet::new();
    let mut me = None;
    let pattern = regex::Regex::new(r"^[A-Za-z0-9_-]+$")?;
    let mut seen = HashSet::new();
    for raw in owners
        .split(|ch: char| ch.is_whitespace() || ch == ',')
        .filter(|s| !s.is_empty())
    {
        let user = raw
            .trim_start_matches("https://github.com/")
            .trim_end_matches('/');
        ensure!(
            pattern.is_match(user),
            "Use a GitHub user or organization name"
        );
        if !seen.insert(user.to_ascii_lowercase()) {
            continue;
        }
        let info = get_json(&c, &format!("users/{user}")).await?;
        let key = if info["type"] == "Organization" {
            format!("orgs/{user}/repos?type=all")
        } else {
            if me.is_none() && accounts::has_token().await? {
                me = Some(s(&get_json(&c, "user").await?, "login"));
            }
            if me
                .as_ref()
                .is_some_and(|login| login.eq_ignore_ascii_case(user))
            {
                "user/repos?affiliation=owner".into()
            } else {
                format!("users/{user}/repos?type=owner")
            }
        };
        for row in list(&c, &key).await? {
            let name = super::repository(&s(&row, "full_name"))?;
            if name
                .split('/')
                .next()
                .is_some_and(|owner| owner.eq_ignore_ascii_case(user))
            {
                result.insert(name);
            }
        }
    }
    Ok(result.into_iter().collect())
}

#[tauri::command]
pub async fn catalog(owners: String) -> Result<Vec<String>, String> {
    repositories(&owners).await.map_err(|e| format!("{e:#}"))
}

async fn names(input: &str) -> Result<Value> {
    let repo = super::repository(input)?;
    let c = client()?;
    let mut values = json!({});
    for kind in ["branches", "tags"] {
        values[kind] = json!(list(&c, &format!("repos/{repo}/{kind}"))
            .await?
            .iter()
            .map(|v| s(v, "name"))
            .collect::<Vec<_>>());
    }
    Ok(values)
}

#[tauri::command]
pub async fn refs(repo: String) -> Result<Value, String> {
    names(&repo).await.map_err(|e| format!("{e:#}"))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn saved_at(seconds: u64) -> String {
    let mut days = seconds / 86400;
    let mut year = 1970;
    let leap = loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let count = if leap { 366 } else { 365 };
        if days < count {
            break leap;
        }
        days -= count;
        year += 1;
    };
    let mut month = 1;
    for length in [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!(
        "{year}-{month:02}-{:02} {:02}:{:02}:{:02} UTC",
        days + 1,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn page(title: &str, source: &str, contents: &str) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let now = saved_at(now);
    let title = escape(title);
    let source = escape(source);
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"><title>{title}</title><style>body{{max-width:58rem;margin:auto;padding:2rem;font:16px/1.6 system-ui;color:#dae3f8;background:#101424;overflow-wrap:anywhere}}h1,h2{{line-height:1.22}}pre,section{{padding:1.2rem;border:1px solid #3c4561;border-radius:.8rem;background:#171d30;white-space:pre-wrap;margin:1rem 0}}a{{color:#b3a5ff}}small{{color:#aab7ce}}pre{{font:inherit;unicode-bidi:plaintext}}</style></head><body><small>Codera Repo Downloader · Saved at {now}</small><h1 dir="auto">{title}</h1><a href="{source}">{source}</a>{contents}</body></html>"#
    )
}

pub(crate) fn release_html(repo: &str, r: &Release) -> String {
    let url = if r.tag == format::SNAPSHOT_TAG {
        format!("https://github.com/{repo}")
    } else {
        format!("https://github.com/{repo}/releases/tag/{}", segment(&r.tag))
    };
    let dtag = format::display_tag(&r.tag);
    let mut body = format!(
        "<p>{} · {}</p><pre>{}</pre><h2>Files</h2><ul>",
        escape(&r.date),
        if r.direct { "Direct asset" } else if r.tag == format::SNAPSHOT_TAG { "Snapshot" } else if r.pre { "Pre-release" } else { "Release" },
        escape(&r.body)
    );
    for file in &r.files {
        let mut link = escape(&file.name);
        if Url::parse(&file.url)
            .is_ok_and(|u| official(&u) && u.username().is_empty() && u.password().is_none())
        {
            link = format!(r#"<a href="{}">{link}</a>"#, escape(&file.url));
        }
        let size = if file.size > 0 {
            format!(" · {}", format::bytes(file.size))
        } else {
            String::new()
        };
        body.push_str(&format!("<li>{link}{size} {}</li>", escape(&file.digest)));
    }
    page(
        &format!("{repo} · {dtag}"),
        &url,
        &format!("{body}</ul>"),
    )
}

fn page_hashes(dir: &Path, count: usize) -> Result<BTreeMap<String, String>> {
    let mut checks = BTreeMap::new();
    let files = ["index.html".to_string(), "releases.html".to_string()]
        .into_iter()
        .chain((1..=count).map(|i| format!("release-{i}.html")));
    for name in files {
        let page = dir.join(&name);
        ensure!(regular(&page), "Missing archived page");
        checks.insert(name, hash(fs::File::open(page)?)?.1);
    }
    Ok(checks)
}

async fn raw(c: &Client, url: &str, blob: bool, missing_ok: bool) -> Result<reqwest::Response> {
    for attempt in 0..4 {
        let mut request = accounts::get(c, url).await?;
        if blob {
            request = request.header("Accept", "application/vnd.github.raw+json")
        }
        let response = match accounts::send(request).await {
            Ok(response) => response,
            Err(_) if attempt < 3 => {
                tokio::time::sleep(Duration::from_secs(1 << attempt)).await;
                continue;
            }
            Err(error) => return Err(error.without_url().into()),
        };
        if missing_ok && response.status() == 404 {
            return Ok(response);
        }
        match accounts::download_response(response).await {
            Ok(response) => return Ok(response),
            Err(error) => {
                let message = error.to_string();
                let wait = message
                    .strip_prefix("wait ")
                    .and_then(|v| v.parse::<u64>().ok());
                if attempt == 3 || wait.is_none() && !message.starts_with("retry ") {
                    return Err(error);
                }
                tokio::time::sleep(Duration::from_secs(wait.unwrap_or(1 << attempt).min(86400)))
                    .await;
            }
        }
    }
    bail!("GitHub retries exhausted")
}

async fn pages(c: &Client, root: &Path, info: &Value, repo: &str) -> Result<Value> {
    let url = format!("https://github.com/{repo}");
    let readme = raw(
        c,
        &format!("https://api.github.com/repos/{repo}/readme"),
        true,
        true,
    )
    .await?;
    let readme = if readme.status() == 404 {
        String::new()
    } else {
        let mut response = readme;
        let mut data = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            ensure!(
                data.len() + chunk.len() <= 16 * 1024 * 1024,
                "README exceeds 16 MiB"
            );
            data.extend_from_slice(&chunk)
        }
        String::from_utf8_lossy(&data).into_owned()
    };
    let mut releases = Vec::new();
    for mut row in list(c, &format!("repos/{repo}/releases")).await? {
        if row["draft"] != false {
            continue;
        }
        let assets = if row["assets"].as_array().is_some_and(|a| a.len() >= 30) {
            list(c, &format!("repos/{repo}/releases/{}/assets", row["id"])).await?
        } else {
            row["assets"].take().as_array().cloned().unwrap_or_default()
        };
        let files = assets
            .iter()
            .map(|v| Asset {
                name: s(v, "name"),
                url: s(v, "browser_download_url"),
                size: v["size"].as_u64().unwrap_or_default(),
                digest: s(v, "digest"),
                source: false,
                selected: false,
            })
            .collect();
        releases.push(Release {
            direct: false,
            tag: s(&row, "tag_name"),
            date: s(&row, "published_at"),
            body: s(&row, "body"),
            latest: false,
            pre: row["prerelease"] == true,
            files,
        });
    }
    let description = s(info, "description");
    let branch = s(info, "default_branch");
    let digest = crate::hex_digest(Sha256::digest(serde_json::to_vec(&(
            &description,
            &branch,
            &readme,
            &releases
        ))?)
    );
    let label = format!("Pages - {}", &digest[..16]);
    let count = releases.len();
    for item in fs::read_dir(root)?.flatten() {
        let path = item.path();
        if !item.file_name().to_string_lossy().starts_with(&label) || !directory(&path) {
            continue;
        }
        let receipt = path.join("pages.json");
        if !regular(&receipt) {
            continue;
        }
        if let Ok(data) = fs::read(receipt) {
            if let (Ok(previous), Ok(checks)) = (
                serde_json::from_slice::<BTreeMap<String, String>>(&data),
                page_hashes(&path, count),
            ) {
                if checks == previous {
                    return Ok(json!({"path":path,"releases":count,"reused":true}));
                }
            }
        }
    }
    let out = new_dir(root, &label)?;
    let mut index = String::from("<p><a href=\"index.html\">Repository</a></p>");
    for (i, r) in releases.iter().enumerate() {
        let name = format!("release-{}.html", i + 1);
        index.push_str(&format!(
            r#"<section><a href="{name}">{}</a> · {} · {} files</section>"#,
            escape(&r.tag),
            escape(&r.date),
            r.files.len()
        ));
        let html = release_html(repo, r)
            .replace("<body>", "<body><a href=\"releases.html\">All releases</a>");
        put(out.join(name), &html)?;
    }
    put(
        out.join("releases.html"),
        &page(
            &format!("{repo} · Releases"),
            &format!("{url}/releases"),
            &index,
        ),
    )?;
    let summary = format!(
        r#"<p>{}</p><p>Default branch · {}</p><a href="releases.html">Releases ({count})</a><h2>Readme</h2><pre>{}</pre>"#,
        escape(&description),
        escape(&branch),
        escape(&readme)
    );
    put(out.join("index.html"), &page(repo, &url, &summary))?;
    put(
        out.join("pages.json"),
        &serde_json::to_string_pretty(&page_hashes(&out, count)?)?,
    )?;
    Ok(json!({"path":out,"releases":count,"reused":false}))
}

// Reject Windows junctions in addition to symbolic links.
fn directory(path: &Path) -> bool {
    let Ok(meta) = path.symlink_metadata() else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    meta.is_dir()
}
fn regular(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.is_file())
}

async fn git(root: &Path, args: &[&str]) -> Result<()> {
    // Resolve an absolute Git executable before entering the user-selected destination.
    let exe = if cfg!(windows) { "git.exe" } else { "git" };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let candidates = ["ProgramW6432", "ProgramFiles", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(|v| {
            let mut dir = PathBuf::from(std::env::var_os(v)?);
            if v == "LOCALAPPDATA" {
                dir.push("Programs")
            }
            Some(dir.join("Git").join("cmd"))
        });
    let bin = candidates
        .chain(std::env::split_paths(&path))
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(exe))
        .find(|path| path.is_file())
        .context("Install Git for Windows to mirror repository history")?;
    let mut cmd = Command::new(bin);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000)
        .args(["-c", "http.sslBackend=schannel", "-c", "core.longpaths=true"]);
    cmd.kill_on_drop(true)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "Never")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env_remove("GITHUB_TOKEN")
        .env_remove("GH_TOKEN")
        .env_remove("GIT_ASKPASS")
        .env_remove("GIT_TEMPLATE_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_TRACE_CURL")
        .env_remove("GIT_CURL_VERBOSE")
        .args([
            "-c",
            "credential.helper=",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "http.followRedirects=false",
            "-c",
            "protocol.allow=never",
            "-c",
            "protocol.https.allow=always",
            "-c",
            "gc.auto=0",
        ]);
    if let Some(header) = accounts::git_header().await? {
        cmd.env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "http.https://github.com/.extraheader")
            .env("GIT_CONFIG_VALUE_0", header);
    } else {
        cmd.env("GIT_CONFIG_COUNT", "0");
    }
    let status = cmd
        .args(args)
        .status()
        .await
        .context("Install Git for Windows to mirror repository history")?;
    ensure!(
        status.success(),
        "Git failed ({status}). Check network and repository access."
    );
    Ok(())
}

async fn mirror(root: &Path, repo: &str) -> Result<Value> {
    let path = root.join("Repository.git");
    let url = format!("https://github.com/{repo}.git");
    let update = directory(&path);
    if update {
        let digest = root.join("git-config.sha256");
        ensure!(
            regular(&digest)
                && regular(&path.join("config"))
                && fs::read_to_string(digest)? == hash(fs::File::open(path.join("config"))?)?.1,
            "Unrecognized or modified Git configuration. Choose another destination."
        );
        git(
            root,
            &[
                "--git-dir=Repository.git",
                "fetch",
                "--atomic",
                "--no-recurse-submodules",
                &url,
                "+refs/*:refs/*",
            ],
        )
        .await?;
    } else {
        ensure!(path.symlink_metadata().is_err(), "Unsafe Git destination");
        // Git for Windows also limits the path it passes to its remote helper.
        let staging = format!("m{:016x}.git", uuid::Uuid::new_v4().as_u64_pair().0);
        git(root, &["clone", "--mirror", "--no-local", &url, &staging]).await?;
        fs::rename(root.join(staging), &path)?;
        put(
            root.join("git-config.sha256"),
            &hash(fs::File::open(path.join("config"))?)?.1,
        )?;
    }
    Ok(json!({"path":path,"updated":update}))
}

fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|part| {
            !part.is_empty()
                && !matches!(part, "." | "..")
                && !part.eq_ignore_ascii_case(".git")
                && !part.eq_ignore_ascii_case("git~1")
                && safe_component(part)
        })
}
fn safe_component(part: &str) -> bool {
    static DEVICE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?i)^(con|prn|aux|nul|conin\$|conout\$|com[\d¹²³]|lpt[\d¹²³]) *(\.|$)")
            .unwrap()
    });
    !part.ends_with([' ', '.'])
        && part.len() <= 255
        && !part
            .chars()
            .any(|c| c.is_control() || "<>:\"\\|?*".contains(c))
        && !DEVICE.is_match(part)
}

fn filters(paths: &str) -> Result<Vec<regex::Regex>> {
    let mut result = vec![];
    for raw in paths.lines().map(str::trim).filter(|v| !v.is_empty()) {
        let raw = raw.trim_end_matches('/');
        ensure!(
            valid_path(&raw.replace(['*', '?'], "x")),
            "Expected a relative path or glob: {raw}"
        );
        let expression = regex::escape(raw)
            .replace(r"\*\*/", "(?:.*/)?")
            .replace(r"\*\*", ".*")
            .replace(r"\*", "[^/]*")
            .replace(r"\?", "[^/]");
        result.push(regex::Regex::new(&format!(r"^{expression}(?:/.*)?$"))?);
    }
    ensure!(!result.is_empty(), "No paths");
    Ok(result)
}

#[derive(Serialize, Deserialize, Clone)]
struct Entry {
    sha: String,
    size: u64,
    sha256: String,
}
type Files = BTreeMap<String, Entry>;
fn oid(sha: &str) -> Result<()> {
    ensure!(
        sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid Git object"
    );
    Ok(())
}

async fn selected_files(c: &Client, repo: &str, tree: &str, paths: &str) -> Result<Files> {
    let rules = filters(paths)?;
    let mut pending = vec![(String::new(), tree.to_string(), true)];
    let mut files = BTreeMap::new();
    let mut seen = HashSet::new();
    let mut matched = vec![false; rules.len()];
    while let Some((prefix, id, recursive)) = pending.pop() {
        oid(&id)?;
        let suffix = if recursive { "?recursive=1" } else { "" };
        let data = api(c, &format!("{repo}/git/trees/{id}{suffix}")).await?;
        if data["truncated"] == true {
            ensure!(recursive, "GitHub returned a truncated tree");
            pending.push((prefix, id, false));
            continue;
        }
        for node in data["tree"].as_array().context("Invalid Git tree")? {
            let name = format!("{prefix}{}", s(node, "path"));
            if !recursive && node["type"] == "tree" {
                pending.push((format!("{name}/"), s(node, "sha"), true));
                continue;
            }
            if node["type"] != "blob" || node["mode"] == "120000" {
                continue;
            }
            let mut include = false;
            for (i, rule) in rules.iter().enumerate() {
                if rule.is_match(&name) {
                    include = true;
                    matched[i] = true
                }
            }
            if !include {
                continue;
            }
            ensure!(valid_path(&name), "Unsupported Windows path: {name}");
            ensure!(seen.insert(name.to_lowercase()), "Case collision: {name}");
            let sha = s(node, "sha");
            oid(&sha)?;
            files.insert(
                name,
                Entry {
                    sha,
                    size: node["size"].as_u64().context("Missing blob size")?,
                    sha256: String::new(),
                },
            );
        }
    }
    if let Some(i) = matched.iter().position(|matched| !*matched) {
        bail!(
            "No regular files matched {}",
            paths
                .lines()
                .filter(|v| !v.trim().is_empty())
                .nth(i)
                .unwrap_or("")
        )
    }
    Ok(files)
}

fn digest_file(path: &Path, expected: &Entry) -> Result<bool> {
    if !regular(path) || path.metadata()?.len() != expected.size {
        return Ok(false);
    }
    let mut f = fs::File::open(path)?;
    let mut sha = sha1::Sha1::new();
    sha.update(format!("blob {}\0", expected.size));
    crate::digest_reader(&mut f, &mut sha)?;
    Ok(crate::hex_digest(sha.finalize()) == expected.sha)
}

async fn download(c: &Client, url: &str, to: &Path, entry: Option<&Entry>) -> Result<String> {
    for attempt in 0..4 {
        let mut response = raw(c, url, entry.is_some(), false).await?;
        let mut file = fs::File::create_new(to)?;
        let mut digest = Sha256::new();
        let mut blob = sha1::Sha1::new();
        if let Some(e) = entry {
            blob.update(format!("blob {}\0", e.size))
        }
        let mut size = 0u64;
        let mut complete = true;
        loop {
            match response.chunk().await {
                Ok(Some(bytes)) => {
                    size += bytes.len() as u64;
                    if let Some(e) = entry {
                        ensure!(size <= e.size, "Git blob larger than expected");
                        blob.update(&bytes)
                    }
                    digest.update(&bytes);
                    file.write_all(&bytes)?;
                }
                Ok(None) => break,
                Err(_) => {
                    complete = false;
                    break;
                }
            }
        }
        if complete
            && entry.is_none_or(|e| size == e.size && crate::hex_digest(blob.finalize()) == e.sha)
        {
            file.sync_all()?;
            return Ok(crate::hex_digest(digest.finalize()));
        }
        drop(file);
        fs::remove_file(to)?;
        if attempt < 3 {
            tokio::time::sleep(Duration::from_secs(1 << attempt)).await
        }
    }
    bail!("Incomplete download or Git object verification failed")
}

fn existing_source(root: &Path, prefix: &str) -> Option<PathBuf> {
    fs::read_dir(root)
        .ok()?
        .flatten()
        .filter(|f| {
            f.file_name().to_string_lossy().starts_with(prefix)
                && directory(&f.path())
                && regular(&f.path().join("source.json"))
        })
        .max_by_key(|f| f.metadata().ok().and_then(|m| m.modified().ok()))
        .map(|f| f.path())
}
fn local_file(root: &Path, name: &str, create: bool) -> Result<PathBuf> {
    ensure!(valid_path(name), "Unsafe file name");
    let mut parent = root.to_owned();
    let mut parts = name.split('/').peekable();
    while let Some(p) = parts.next() {
        parent.push(p);
        if parts.peek().is_some() {
            if create && !parent.exists() {
                fs::create_dir(&parent)?
            }
            ensure!(directory(&parent), "Unsafe source directory")
        }
    }
    Ok(parent)
}

async fn snapshot(
    c: &Client,
    root: &Path,
    repo: &str,
    reference: &str,
    paths: &str,
) -> Result<Value> {
    ensure!(
        !reference.is_empty()
            && reference != "."
            && reference != ".."
            && !reference.chars().any(char::is_control),
        "Invalid ref"
    );
    let commit = api(c, &format!("{repo}/commits/{}", segment(reference))).await?;
    let sha = s(&commit, "sha");
    oid(&sha)?;
    let all = paths == "." || paths.is_empty();
    let label = if all {
        format!("Source - {sha}")
    } else {
        let filter = crate::hex_digest(Sha256::digest(paths.as_bytes()));
        format!("Files - {} - ", &filter[..16])
    };
    let previous = existing_source(root, &label);
    let prev = previous
        .as_ref()
        .and_then(|dir| fs::read(dir.join("source.json")).ok())
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .unwrap_or_default();
    if all {
        if let Some(ref dir) = previous {
            let zip = dir.join("Source.zip");
            if prev["commit"] == sha
                && regular(&zip)
                && hash(fs::File::open(&zip)?)?.1 == prev["sha256"]
            {
                return Ok(json!({"path":dir,"commit":sha,"reused":1,"downloaded":0}));
            }
        }
        let out = new_dir(root, &label)?;
        let zip = out.join("Source.zip");
        let digest = download(
            c,
            &format!("https://api.github.com/repos/{repo}/zipball/{sha}"),
            &zip,
            None,
        )
        .await?;
        let validation = tokio::task::spawn_blocking(move || -> Result<()> {
            let mut data = zip::ZipArchive::new(fs::File::open(zip)?)?;
            ensure!(!data.is_empty(), "Empty archive");
            for i in 0..data.len() {
                std::io::copy(&mut data.by_index(i)?, &mut std::io::sink())?;
            }
            Ok(())
        });
        validation.await??;
        let record = json!({"repo":repo,"commit":sha,"reference":reference,"sha256":digest});
        put(
            out.join("source.json"),
            &serde_json::to_string_pretty(&record)?,
        )?;
        return Ok(json!({"path":out,"commit":sha,"downloaded":1,"reused":0}));
    }
    let tree = s(&commit["commit"]["tree"], "sha");
    let mut files = selected_files(c, repo, &tree, paths).await?;
    let mut reuse = HashMap::new();
    if let Some(dir) = &previous {
        let src = dir.join("Files");
        if directory(&src) {
            for (name, file) in &files {
                let candidate = local_file(&src, name, false);
                if let Ok(path) = candidate {
                    if digest_file(&path, file)? {
                        reuse.insert(name.clone(), path);
                    }
                }
            }
            if prev["commit"] == sha && reuse.len() == files.len() {
                return Ok(json!({"path":dir,"commit":sha,"downloaded":0,"reused":reuse.len()}));
            }
        }
    }
    let out = new_dir(root, &format!("{label}{}", &sha[..12]))?;
    let dest = out.join("Files");
    fs::create_dir(&dest)?;
    for (name, file) in &mut files {
        let target = local_file(&dest, name, true)?;
        if let Some(path) = reuse.get(name) {
            let mut from = fs::File::open(path)?;
            let mut to = fs::File::create_new(&target)?;
            std::io::copy(&mut from, &mut to)?;
            drop(to);
            ensure!(digest_file(&target, file)?, "Source changed while copying");
            file.sha256 = hash(fs::File::open(&target)?)?.1;
        } else {
            let url = format!("https://api.github.com/repos/{repo}/git/blobs/{}", file.sha);
            file.sha256 = download(c, &url, &target, Some(file)).await?;
        }
    }
    let manifest = json!({"repo":repo,"reference":reference,"commit":sha,"files":files});
    put(
        out.join("source.json"),
        &serde_json::to_string_pretty(&manifest)?,
    )?;
    Ok(json!({"path":out,"commit":sha,"downloaded":files.len()-reuse.len(),"reused":reuse.len()}))
}

pub(crate) async fn backup_repo(
    input: &str,
    dir: &str,
    reference: &str,
    paths: &str,
    history: bool,
    offline: bool,
) -> Result<Value> {
    let repo = super::repository(input)?;
    let root = Path::new(dir);
    ensure!(
        root.is_absolute() && root.is_dir(),
        "Choose an existing destination"
    );
    let c = client()?;
    let info = api(&c, &repo).await?;
    let repo = super::repository(&s(&info, "full_name"))?;
    let id = info["id"].as_u64().context("Missing repository id")?;
    let out = root.join(format!("GitHub - {} - {id}", safe(&repo.replace('/', "_"))));
    let marker = out.join("Repository.url");
    let identity = format!("[InternetShortcut]\r\nURL=https://github.com/{repo}\r\n");
    if !out.exists() {
        fs::create_dir(&out)?;
        put(marker.clone(), &identity)?;
    }
    ensure!(
        directory(&out) && regular(&marker) && fs::read_to_string(&marker)? == identity,
        "Unexpected repository folder"
    );
    let lock = fs::File::open(marker)?;
    fs2::FileExt::try_lock_exclusive(&lock).context("Backup already active")?;
    let mut result = json!({"path":out,"repo":repo});
    if history {
        result["mirror"] = mirror(&out, &repo).await?;
    }
    if !paths.trim().is_empty() || (!history && !offline) {
        let branch = s(&info, "default_branch");
        let reference = if reference.trim().is_empty() {
            branch.as_str()
        } else {
            reference.trim()
        };
        result["source"] = snapshot(&c, &out, &repo, reference, paths.trim()).await?;
    }
    if offline {
        result["pages"] = pages(&c, &out, &info, &repo).await?;
    }
    Ok(result)
}

static CANCEL: LazyLock<Mutex<HashMap<String, oneshot::Sender<()>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[tauri::command]
pub fn stop_backup(id: String) {
    if let Ok(mut tasks) = CANCEL.lock() {
        if let Some(stop) = tasks.remove(&id) {
            let _ = stop.send(());
        }
    }
}

#[tauri::command]
pub async fn backup(
    id: String,
    repo: String,
    dir: String,
    reference: String,
    paths: String,
    mirror: bool,
    pages: bool,
) -> Result<Value, String> {
    let (signal, stop) = oneshot::channel();
    {
        let mut tasks = CANCEL.lock().map_err(|_| "Task lock unavailable")?;
        if tasks.contains_key(&id) {
            return Err("Task already active".into());
        }
        tasks.insert(id.clone(), signal);
    }
    let result = tokio::select! {
        result=backup_repo(&repo,&dir,&reference,&paths,mirror,pages)=>result.map_err(|e|format!("{e:#}")),
        _=stop=>Err("Cancelled".into())
    };
    if let Ok(mut tasks) = CANCEL.lock() {
        tasks.remove(&id);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_notes_are_inert() {
        assert_eq!(saved_at(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(saved_at(951782400), "2000-02-29 00:00:00 UTC");
        let value = Release {
            direct: false,
            tag: "feature/test".into(),
            date: String::new(),
            pre: true,
            latest: false,
            body: "<script>alert(1)</script>\"&".into(),
            files: vec![],
        };
        let doc = release_html("octocat/Hello-World", &value);
        assert!(!doc.contains("<script>"));
        assert!(doc.contains("&lt;script&gt;"));
        assert!(doc.contains("feature%2Ftest"));
    }
    #[test]
    fn safe_files_and_globs() -> Result<()> {
        for path in [
            "../a",
            "b/../../a",
            "a//b",
            "file:stream",
            "a/NUL.exe",
            "foo/.Git/config",
            "CON",
            "a\\b",
            "file.",
        ] {
            assert!(!valid_path(path), "{path}")
        }
        let rules = filters("src/**/*.rs\nREADME.md\nstyles/")?;
        assert!(rules[0].is_match("src/a/main.rs"));
        assert!(rules[0].is_match("src/main.rs"));
        assert!(rules[1].is_match("README.md"));
        assert!(rules[2].is_match("styles/main.css"));
        assert!(!rules[2].is_match("styles.test/file.css"));
        Ok(())
    }
    #[tokio::test]
    #[ignore = "Live GitHub and Git installation required"]
    async fn repository_roundtrip() -> Result<()> {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&root)?;
        let dir = root.to_str().unwrap();
        let a = backup_repo("octocat/Hello-World", dir, "master", "README", true, true).await?;
        assert!(Path::new(a["pages"]["path"].as_str().unwrap())
            .join("index.html")
            .is_file());
        assert_eq!(a["source"]["downloaded"], 1);
        let b = backup_repo(
            "octocat/Hello-World",
            dir,
            a["source"]["commit"].as_str().unwrap(),
            "README",
            true,
            true,
        )
        .await?;
        assert_eq!(b["mirror"]["updated"], true);
        assert_eq!(b["source"]["reused"], 1);
        assert_eq!(b["pages"]["reused"], true);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
