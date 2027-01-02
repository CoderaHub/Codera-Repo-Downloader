//! Hugging Face metadata and credentials. Never use the GitHub session or its quota.
use super::*;
use rusqlite::OptionalExtension;
use std::os::windows::fs::MetadataExt;
use std::{
    collections::{BTreeMap, HashSet},
    sync::Mutex,
    time::Instant,
};
mod storage;
mod transfer;
pub(super) use storage::{remove, verify_row};
pub(super) use transfer::run;
pub(crate) use storage::{
    child, regular, try_lock_root, upsert_binding, get_binding,
};
pub(crate) use transfer::{client_hf_pub, token_pub, api_pub};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Spec {
    pub(crate) kind: String,
    pub(crate) repo: String,
    pub(crate) revision: String,
    #[serde(default)]
    pub(crate) account: String,
    #[serde(default)]
    pub(crate) cli: bool,
    #[serde(default)]
    pub(crate) folder: String,
    #[serde(default)]
    pub(crate) import: bool,
    #[serde(default, rename = "revisionRef")]
    pub(crate) revision_ref: String,
    #[serde(default, rename = "revisionMode")]
    pub(crate) revision_mode: String,
    #[serde(default, rename = "resolvedFolder")]
    pub(crate) resolved_folder: String,
    #[serde(default, rename = "layoutMode")]
    pub(crate) layout_mode: String,
    #[serde(default, rename = "directTarget")]
    pub(crate) direct_target: bool,
    #[serde(default, rename = "selectionMode")]
    pub(crate) selection_mode: String,
    #[serde(default, rename = "resolvedRoot")]
    pub(crate) resolved_root: String,
}
pub(crate) fn validate_params(kind: &str, repo: &str, revision: &str, account: &str) -> Result<()> {
    ensure!(
        matches!(kind, "models" | "datasets" | "spaces"),
        "Unknown Hub type"
    );
    ensure!(
        (1..=2).contains(&repo.split('/').count()) && repo.split('/').all(identifier),
        "Invalid Hub repository"
    );
    ensure!(
        revision.len() <= 200 && revision.split('/').all(identifier),
        "Invalid revision"
    );
    ensure!(
        account.is_empty() || identifier(account),
        "Invalid account"
    );
    Ok(())
}
impl Spec {
    fn validate(&self) -> Result<()> {
        validate_params(&self.kind, &self.repo, &self.revision, &self.account)
    }
    fn base(&self) -> String {
        let prefix = match self.kind.as_str() {
            "datasets" => "datasets/",
            "spaces" => "spaces/",
            _ => "",
        };
        format!("https://huggingface.co/{prefix}{}", self.repo)
    }
    fn url(&self, file: &str) -> Result<Url> {
        let mut u = Url::parse(&self.base())?;
        u.path_segments_mut()
            .unwrap()
            .push("resolve")
            .push(&self.revision)
            .extend(file.split('/'));
        Ok(u)
    }
}
fn identifier(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 128
        && !matches!(v, "." | "..")
        && v.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}
fn component(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 240
        && !p.ends_with(['.', ' '])
        && !p
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
        && !matches!(
            p.split('.')
                .next()
                .unwrap()
                .trim()
                .to_ascii_uppercase()
                .as_str(),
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
        )
}
fn relative(path: &str) -> bool {
    path.split('/').all(component) && !path.to_lowercase().starts_with(".archivist/")
}
fn hex(v: &str, len: usize) -> bool {
    v.len() == len && v.bytes().all(|c| c.is_ascii_hexdigit())
}
fn client_hf() -> Result<Client> {
    static POOL: std::sync::OnceLock<Client> = std::sync::OnceLock::new();
    if let Some(client)=POOL.get() {return Ok(client.clone())}
    let client=Client::builder()
        .pool_max_idle_per_host(6)
        .pool_idle_timeout(Duration::from_secs(45))
        .user_agent(concat!(
            "Codera-Repo-Downloader/",
            env!("CARGO_PKG_VERSION")
        ))
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(45))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    Ok(POOL.get_or_init(||client).clone())
}
fn trusted(u: &Url) -> bool {
    u.scheme() == "https"
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && u.host_str().is_some_and(|h| {
            h == "huggingface.co" || h.ends_with(".huggingface.co") || h.ends_with(".hf.co")
        })
}
async fn get(c: &Client, mut u: Url, key: &str, pos: u64) -> Result<reqwest::Response> {
    for _ in 0..8 {
        ensure!(trusted(&u), "Untrusted Hub redirect");
        let mut req = c.get(u.clone());
        if u.host_str() == Some("huggingface.co") && !key.is_empty() {
            req = req.bearer_auth(key);
        }
        if pos > 0 {
            req = req.header("Range", format!("bytes={pos}-"));
        }
        let res = req
            .send()
            .await
            .map_err(|_| anyhow::anyhow!("Hub connection failed"))?;
        if res.status().is_redirection() {
            u = u.join(
                res.headers()
                    .get("location")
                    .context("Missing redirect")?
                    .to_str()?,
            )?;
            continue;
        }
        return Ok(res);
    }
    bail!("Too many Hub redirects")
}
async fn body(c: &Client, url: Url, key: &str, max: usize) -> Result<Vec<u8>> {
    let mut r = get(c, url, key, 0).await?;
    ensure!(r.status().is_success(), "Hub HTTP {}", r.status().as_u16());
    let mut bytes = Vec::new();
    while let Some(b) = r
        .chunk()
        .await
        .map_err(|_| anyhow::anyhow!("Hub response interrupted"))?
    {
        ensure!(bytes.len() + b.len() <= max, "Hub response too large");
        bytes.extend_from_slice(&b);
    }
    Ok(bytes)
}
async fn api(c: &Client, path: &str, key: &str) -> Result<Value> {
    let u = Url::parse(&format!("https://huggingface.co/api/{path}"))?;
    Ok(serde_json::from_slice(
        &body(c, u, key, 32 * 1024 * 1024).await?,
    )?)
}
static SESSION: Mutex<Option<(String, String)>> = Mutex::new(None);
fn credentials(app: &tauri::AppHandle) -> Result<rusqlite::Connection> {
    let db = database(app)?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS hub_accounts(login TEXT PRIMARY KEY,value BLOB NOT NULL)",
    )?;
    Ok(db)
}
fn token(app: &tauri::AppHandle, account: &str) -> Result<String> {
    if account.is_empty() {
        return Ok(String::new());
    }
    if let Some((n, t)) = SESSION.lock().unwrap().as_ref() {
        if n == account {
            return Ok(t.clone());
        }
    }
    let data: Vec<u8> = credentials(app)?
        .query_row(
            "SELECT value FROM hub_accounts WHERE login=?1",
            [account],
            |r| r.get(0),
        )
        .context("Sign in to the selected Hub account again")?;
    accounts::protection::unseal(&format!("hub/{account}"), &data)
}
fn account_list(app: &tauri::AppHandle) -> Result<Value> {
    let db = credentials(app)?;
    let mut q = db.prepare("SELECT login FROM hub_accounts ORDER BY login")?;
    let mut users = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    if let Some((name, _)) = SESSION.lock().unwrap().as_ref() {
        if !users.contains(name) {
            users.push(name.clone())
        }
    }
    Ok(json!(users))
}
#[tauri::command]
pub async fn hub_api(
    app: tauri::AppHandle,
    action: String,
    request: Value,
) -> Result<Value, String> {
    async fn handle(app: &tauri::AppHandle, action: &str, q: Value) -> Result<Value> {
        let c = client_hf()?;
        let account = s(&q, "account");
        match action {
            "accounts" => return account_list(app),
            "logout" => {
                credentials(app)?.execute("DELETE FROM hub_accounts WHERE login=?1", [&account])?;
                let mut session = SESSION.lock().unwrap();
                if session.as_ref().is_some_and(|(n, _)| n == &account) {
                    *session = None
                }
                return Ok(Value::Null);
            }
            "login" => {
                let key = s(&q, "token");
                ensure!(
                    key.starts_with("hf_")
                        && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
                    "Invalid Hub token"
                );
                let user = s(&api(&c, "whoami-v2", &key).await?, "name");
                ensure!(identifier(&user), "Invalid account");
                if q["remember"] == true {
                    let blob = accounts::protection::seal(&format!("hub/{user}"), &key)?;
                    credentials(app)?.execute(
                        "INSERT OR REPLACE INTO hub_accounts VALUES(?1,?2)",
                        rusqlite::params![&user, blob],
                    )?;
                    let mut session = SESSION.lock().unwrap();
                    if session.as_ref().is_some_and(|(n, _)| n == &user) {
                        *session = None
                    }
                } else {
                    *SESSION.lock().unwrap() = Some((user.clone(), key));
                }
                return Ok(json!(user));
            }
            _ => {}
        }
        let spec: Spec = serde_json::from_value(q.clone())?;
        spec.validate()?;
        if action == "plan_path" {
            let db = database(app).ok();
            let planned = storage::plan_destination(&s(&q, "dir"), &spec, db.as_ref())?;
            return Ok(serde_json::to_value(planned)?);
        }
        let key = token(app, &spec.account)?;
        let endpoint = format!("{}/{}", spec.kind, spec.repo);
        match action {
            "search" => {
                let query = s(&q, "query");
                let rows = api(
                    &c,
                    &format!("{}?limit=40&search={}", spec.kind, segment(query.trim())),
                    &key,
                )
                .await?;
                Ok(Value::Array(
                    rows.as_array()
                        .context("Missing results")?
                        .iter()
                        .map(
                            |x| json!({"id":x["id"],"likes":x["likes"],"downloads":x["downloads"]}),
                        )
                        .collect(),
                ))
            }
            "refs" => {
                let data = api(&c, &format!("{endpoint}/refs"), &key).await?;
                Ok(Value::Array(
                    ["branches", "tags"]
                        .iter()
                        .flat_map(|k| data[*k].as_array().into_iter().flatten())
                        .map(|v| v["name"].clone())
                        .collect(),
                ))
            }
            "card" => Ok(json!(String::from_utf8_lossy(
                &body(&c, spec.url("README.md")?, &key, 2 * 1024 * 1024).await?
            ))),
            "preview" | "head" => {
                let path = format!("{endpoint}/revision/{}", segment(&spec.revision));
                if action == "head" {
                    return Ok(api(&c, &path, &key).await?["sha"].clone());
                }
                let data = api(&c, &format!("{path}?blobs=true"), &key).await?;
                let sha = s(&data, "sha");
                ensure!(hex(&sha, 40), "Invalid Hub revision");
                let mut seen = HashSet::new();
                let mut list = vec![];
                for item in data["siblings"].as_array().context("No files")? {
                    let name = s(item, "rfilename");
                    let lfs = s(&item["lfs"], "sha256");
                    let git = s(item, "blobId");
                    let digest = if hex(&lfs, 64) {
                        format!("sha256:{lfs}")
                    } else {
                        ensure!(
                            item["lfs"].is_null() && hex(&git, 40),
                            "Missing file digest"
                        );
                        format!("git:{git}")
                    };
                    let size = item["size"].as_u64().context("Unknown Hub size")?;
                    ensure!(seen.insert(name.to_lowercase()), "Duplicate Windows path");
                    list.push(
                        json!({"name":name,"size":size,"digest":digest,"safe":relative(&name)&&!name.to_lowercase().starts_with(".codera-")}),
                    );
                }
                let (free, _) = preview_destination(&s(&q, "dir"))?;
                Ok(
                    json!({"revision":sha,"files":list,"free":free,"license":data["cardData"]["license"],"gated":data["gated"]}),
                )
            }
            _ => bail!("Unknown Hub action"),
        }
    }
    handle(&app, &action, request)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_hosts_and_revision() -> Result<()> {
        for path in [
            "../file",
            "x/../foo",
            "C:/file",
            "one\\two",
            "a//b",
            "con.md",
            "nul",
            ".archivist/a",
            "a:alternate",
            "a.",
        ] {
            assert!(!relative(path), "{path}");
        }
        assert!(relative("docs/العربية.json"));
        for u in [
            "https://huggingface.co.example.org",
            "https://user@huggingface.co",
            "http://huggingface.co",
            "https://github.com",
            "https://huggingface.co:8000",
        ] {
            assert!(!trusted(&Url::parse(u)?));
        }
        let s: Spec = serde_json::from_value(
            json!({"kind":"datasets","repo":"org/demo","revision":"refs/pr/3"}),
        )?;
        s.validate()?;
        assert_eq!(
            s.url("a b/c")?.as_str(),
            "https://huggingface.co/datasets/org/demo/resolve/refs%2Fpr%2F3/a%20b/c"
        );
        Ok(())
    }
    #[test]
    fn revision_naming_collision_and_legacy_compat() -> Result<()> {
        let base = new_dir(&std::env::temp_dir(), "hf-rev-plan")?;
        let dir = base.to_str().unwrap();
        let sha1 = "abcdef1234561111111111111111111111111111";
        let sha2 = "abcdef1234562222222222222222222222222222";

        // 1. Default full mode in legacy layout preserves 40-char path and allows hf CLI.
        let spec_full: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "legacy"
        }))?;
        let p_full = storage::plan_destination(dir, &spec_full, None)?;
        assert_eq!(p_full.folder, sha1);
        assert!(!p_full.collision);
        assert!(p_full.cli_allowed);
        assert_eq!(p_full.existing_status, "none");

        // 2. Project Folder mode (new default) puts contents directly under <dir>/tiny
        let spec_proj: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "project"
        }))?;
        let p_proj = storage::plan_destination(dir, &spec_proj, None)?;
        assert_eq!(PathBuf::from(&p_proj.path), base.join("tiny"));
        assert!(!p_proj.cli_allowed);

        // Direct target uses the selected folder directly without adding tiny/tiny
        let spec_direct: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "project", "directTarget": true
        }))?;
        let p_direct = storage::plan_destination(dir, &spec_direct, None)?;
        assert_eq!(PathBuf::from(&p_direct.path), base);

        // Anti-duplication: if dir itself ends with "tiny" and is empty/same project, never create tiny/tiny!
        let tiny_dir = base.join("tiny");
        fs::create_dir_all(&tiny_dir)?;
        let p_anti_dup = storage::plan_destination(tiny_dir.to_str().unwrap(), &spec_proj, None)?;
        assert_eq!(PathBuf::from(&p_anti_dup.path), tiny_dir);
        fs::remove_dir_all(&tiny_dir)?;

        // Owner / Project mode
        let spec_owner: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "owner_project"
        }))?;
        let p_owner = storage::plan_destination(dir, &spec_owner, None)?;
        assert_eq!(PathBuf::from(&p_owner.path), base.join("org").join("tiny"));
        assert!(!p_owner.cli_allowed);

        // Custom folder name overrides project name cleanly
        let spec_custom: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "project", "folder": "MyModel"
        }))?;
        let p_custom = storage::plan_destination(dir, &spec_custom, None)?;
        assert_eq!(PathBuf::from(&p_custom.path), base.join("MyModel"));

        // 3. Separate Revisions short mode (12 chars) disables hf CLI.
        let spec_short1: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "legacy", "revisionMode": "short"
        }))?;
        let p1 = storage::plan_destination(dir, &spec_short1, None)?;
        assert_eq!(p1.folder, &sha1[..12]);
        assert!(!p1.cli_allowed);
        // Simulate sha1 folder written with marker (read-only legacy recognition test).
        fs::create_dir_all(&p1.path)?;
        storage::write_marker(Path::new(&p1.path), &spec_short1)?;
        // Planning sha1 again reuses its own folder.
        let p1_again = storage::plan_destination(dir, &spec_short1, None)?;
        assert_eq!(p1_again.folder, &sha1[..12]);
        assert!(!p1_again.collision);

        // 4. Different SHA sharing the same 12-char prefix auto-extends instead of colliding.
        let spec_short2: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha2, "layoutMode": "legacy", "revisionMode": "short"
        }))?;
        let p2 = storage::plan_destination(dir, &spec_short2, None)?;
        assert_ne!(p2.folder, p1.folder);
        assert_eq!(p2.folder, &sha2[..16]);
        assert!(p2.collision);

        // 5. Unidentified existing folder is NEVER adopted or merged.
        let mystery = base.join("models").join("org").join("tiny").join(&sha2[..16]);
        fs::create_dir_all(&mystery)?;
        let p2_safe = storage::plan_destination(dir, &spec_short2, None)?;
        assert_ne!(p2_safe.folder, &sha2[..16]);
        assert_eq!(p2_safe.folder, &sha2[..20]);
        assert!(p2_safe.collision);

        // 6. Ref + short handles slashes, reserved Windows names, and avoids duplicating SHA.
        assert_eq!(storage::sanitize_ref("feature/audio"), "feature_audio");
        assert_eq!(storage::sanitize_ref("refs/pr/3"), "refs_pr_3");
        assert_eq!(storage::sanitize_ref("CON"), "_CON");
        assert_eq!(storage::sanitize_ref(sha1), "");
        let spec_ref: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "legacy",
            "revisionMode": "ref_short", "revisionRef": "feature/audio"
        }))?;
        let p_ref = storage::plan_destination(dir, &spec_ref, None)?;
        assert_eq!(p_ref.folder, format!("feature_audio-{}", &sha1[..12]));
        assert!(!p_ref.cli_allowed);

        // 7. Separate Revisions mode puts revision folder directly under project folder (no kind/owner layers).
        let spec_sep: Spec = serde_json::from_value(json!({
            "kind": "models", "repo": "org/tiny", "revision": sha1, "layoutMode": "separate_revisions",
            "revisionMode": "ref_short", "revisionRef": "main"
        }))?;
        let p_sep = storage::plan_destination(dir, &spec_sep, None)?;
        assert_eq!(PathBuf::from(&p_sep.path), base.join("tiny").join(format!("main-{}", &sha1[..12])));

        // 8. Changing default mode does not alter an already-pinned job's resolvedRoot or resolvedFolder.
        let pinned_job: Job = serde_json::from_value(json!({
            "id": "job1", "batch": "b1", "dir": dir, "repo": "hf/models/org/tiny",
            "home": "", "branch": "feature/audio", "name": "org/tiny",
            "engine": "none", "speed": 0, "parallel": 1, "docs": false, "links": false, "ar": false,
            "r": { "tag": sha1, "date": "", "pre": false, "latest": true, "body": "", "files": [] },
            "hub": {
                "kind": "models", "repo": "org/tiny", "revision": sha1,
                "revisionMode": "ref_short", "revisionRef": "feature/audio",
                "resolvedFolder": p_ref.folder
            }
        }))?;
        let resolved_root = storage::root(&pinned_job, pinned_job.hub.as_ref().unwrap(), false)?;
        assert_eq!(resolved_root, PathBuf::from(&p_ref.path));

        // 9. Legacy 40-char folder without marker is recognized and preserved.
        let legacy_path = base.join("models").join("org").join("tiny").join(sha1);
        fs::create_dir_all(&legacy_path)?;
        assert_eq!(
            storage::identify_existing_revision(&legacy_path, None, "models", "org/tiny")?,
            Some(sha1.to_string())
        );

        // 10. Direct mode creates NO permanent .codera-revision.json marker on disk!
        let direct_test_dir = base.join("direct-clean");
        let direct_job: Job = serde_json::from_value(json!({
            "id": "job2", "batch": "b2", "dir": direct_test_dir.to_str().unwrap(), "repo": "hf/models/org/tiny",
            "home": "", "branch": "main", "name": "org/tiny",
            "engine": "none", "speed": 0, "parallel": 1, "docs": false, "links": false, "ar": false,
            "r": { "tag": sha1, "date": "", "pre": false, "latest": true, "body": "", "files": [] },
            "hub": {
                "kind": "models", "repo": "org/tiny", "revision": sha1,
                "layoutMode": "project", "directTarget": true,
                "resolvedRoot": direct_test_dir.to_str().unwrap()
            }
        }))?;
        let direct_out = storage::root(&direct_job, direct_job.hub.as_ref().unwrap(), true)?;
        assert_eq!(direct_out, direct_test_dir);
        assert!(!direct_test_dir.join(".codera-revision.json").exists());

        fs::remove_dir_all(base)?;
        Ok(())
    }
    #[test]
    fn isolated_credentials() -> Result<()> {
        let blob = accounts::protection::seal("hub/example", "sample-value")?;
        assert_eq!(
            accounts::protection::unseal("hub/example", &blob)?,
            "sample-value"
        );
        assert!(accounts::protection::unseal("hub/another", &blob).is_err());
        assert!(accounts::protection::unseal("account/example", &blob).is_err());
        Ok(())
    }
    #[test]
    fn checks_both_git_and_lfs_metadata() -> Result<()> {
        let p = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::write(&p, b"hello\n")?;
        let mut asset = Asset {
            name: "hello.txt".into(),
            url: String::new(),
            digest: "git:ce013625030ba8dba906f756967f9e9ca394464a".into(),
            source: false,
            selected: true,
            size: 6,
        };
        let digest = storage::checked(&p, &asset)?;
        asset.digest = format!("sha256:{digest}");
        assert_eq!(storage::checked(&p, &asset)?, digest);
        fs::write(&p, b"Hello\n")?;
        assert!(storage::checked(&p, &asset).is_err());
        fs::remove_file(p)?;
        Ok(())
    }
    #[tokio::test]
    #[ignore = "Requires public Hugging Face access"]
    async fn public_pinned_snapshot() -> Result<()> {
        let c = client_hf()?;
        let v = api(
            &c,
            "models/google-bert/bert-base-uncased/revision/main?blobs=true",
            "",
        )
        .await?;
        let h: Spec = serde_json::from_value(
            json!({"kind":"models","repo":"google-bert/bert-base-uncased","revision":v["sha"]}),
        )?;
        assert!(hex(&h.revision, 40));
        let config = body(&c, h.url("config.json")?, "", 65536).await?;
        assert_eq!(
            serde_json::from_slice::<Value>(&config)?["model_type"],
            "bert"
        );
        Ok(())
    }
}
