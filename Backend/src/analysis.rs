//! Release discovery. Cache only short-lived GitHub metadata. Destination state
//! and the active identity are checked anew on every preview.
use super::*;
use std::{
    collections::{HashMap, VecDeque},
    future::Future,
    sync::{Arc, LazyLock, Mutex, Weak},
    time::Instant,
};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Scope {
    All,
    Latest,
    Tag(String),
}

fn query(input: &str, latest_only: bool) -> Result<(String, Scope)> {
    let input = input
        .trim()
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('/');
    if let Some((base, tag)) = input.split_once("/releases/tag/") {
        // A literal plus in a Git tag is not a space. Decode once and re-encode
        // the entire ref as one segment when constructing the API endpoint.
        let mut url = Url::parse("https://github.com/")?;
        url.set_query(Some(&format!(
            "v={}",
            tag.replace('+', "%2B").replace('&', "%26")
        )));
        let tag = url
            .query_pairs()
            .next()
            .context("Missing release tag")?
            .1
            .into_owned();
        ensure!(
            tag.split('/').all(|part| !matches!(part, "" | "." | ".."))
                && !tag.contains(['\u{fffd}', '\\'])
                && !tag.chars().any(char::is_control),
            "Invalid release tag"
        );
        return Ok((repository(base)?, Scope::Tag(tag)));
    }
    if let Some(base) = input.strip_suffix("/releases/latest") {
        return Ok((repository(base)?, Scope::Latest));
    }
    Ok((
        repository(input)?,
        if latest_only {
            Scope::Latest
        } else {
            Scope::All
        },
    ))
}

#[derive(Clone, Hash, Eq, PartialEq)]
struct Key {
    repo: String,
    // An opaque, in-memory identity partitions private metadata even when a
    // saved credential is replaced with a differently scoped one for the same login.
    identity: Option<[u8; 32]>,
}
impl Key {
    fn new(repo: &str, secret: Option<&str>) -> Self {
        Self {
            repo: repo.to_ascii_lowercase(),
            identity: secret.map(|t| Sha256::digest(t.as_bytes()).into()),
        }
    }
}

struct Entry {
    key: Key,
    scope: Scope,
    project: Project,
    timestamp: Instant,
    bytes: usize,
}

pub(super) fn refresh_repository(repo:&str){
    CACHE.lock().unwrap().entries.retain(|e|!e.key.repo.eq_ignore_ascii_case(repo));
}
const TTL: Duration = Duration::from_secs(60);
static BUDGET: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(16*1024*1024);
#[tauri::command]
pub fn metadata_budget(mib:usize)->Result<(),String>{
    if !matches!(mib,4|8|16|32|64){return Err("Invalid metadata cache size".into())}
    let size=mib*1024*1024;
    let mut cache=CACHE.lock().map_err(|_|"Cache unavailable")?;
    BUDGET.store(size,std::sync::atomic::Ordering::Relaxed);
    while cache.entries.iter().map(|e|e.bytes).sum::<usize>()>size {cache.entries.pop_front();}
    Ok(())
}

#[derive(Default)]
struct Cache {
    entries: VecDeque<Entry>,
    gates: HashMap<Key, Weak<tokio::sync::Mutex<()>>>,
}
impl Cache {
    // Concurrent previews for the same repository share a single fetch. Other
    // repositories and other identities remain free to make progress.
    fn gate(&mut self, key: &Key) -> Arc<tokio::sync::Mutex<()>> {
        self.gates.retain(|_, gate| gate.strong_count() > 0);
        let gate = self.gates.entry(key.clone()).or_default();
        if let Some(lock) = gate.upgrade() {
            return lock;
        }
        let lock = Arc::new(tokio::sync::Mutex::new(()));
        *gate = Arc::downgrade(&lock);
        lock
    }

    fn get(&mut self, key: &Key, scope: &Scope) -> Option<Project> {
        self.entries.retain(|e| e.timestamp.elapsed() < TTL);
        for entry in self.entries.iter().rev().filter(|e| &e.key == key) {
            if &entry.scope == scope {
                return Some(entry.project.clone());
            }
            if entry.scope == Scope::All {
                let p = &entry.project;
                let single = p.releases.iter().find(|r| match scope {
                    Scope::Latest => r.latest,
                    Scope::Tag(tag) => &r.tag == tag && r.tag != "no-published-release",
                    Scope::All => false,
                });
                if let Some(r) = single {
                    return Some(Project {
                        source_info: None,
                        repo: p.repo.clone(),
                        home: p.home.clone(),
                        branch: p.branch.clone(),
                        releases: vec![r.clone()],
                        free: 0,
                        existing: vec![],
                    });
                }
            }
        }
        None
    }

    fn insert(&mut self, key: Key, scope: Scope, p: &Project) {
        let bytes = p.repo.len()
            + p.branch.len()
            + p.home.len()
            + p.releases
                .iter()
                .map(|r| {
                    std::mem::size_of::<Release>()
                        + r.tag.len()
                        + r.date.len()
                        + r.body.len()
                        + r.files
                            .iter()
                            .map(|a| {
                                std::mem::size_of::<Asset>()
                                    + a.url.len()
                                    + a.digest.len()
                                    + a.name.len()
                            })
                            .sum::<usize>()
                })
                .sum::<usize>();
        let budget=BUDGET.load(std::sync::atomic::Ordering::Relaxed);
        if bytes > budget {
            return;
        }
        let mut used = self.entries.iter().map(|e| e.bytes).sum::<usize>();
        while used + bytes > budget || self.entries.len() >= 12 {
            if let Some(removed) = self.entries.pop_front() {
                used -= removed.bytes;
            } else {
                break;
            }
        }
        self.entries.push_back(Entry {
            key,
            scope,
            project: p.clone(),
            timestamp: Instant::now(),
            bytes,
        });
    }
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Default::default);

pub(super) async fn inspect(input: &str, dir: &str, latest_only: bool) -> Result<Project> {
    let (repo, scope) = query(input, latest_only)?;
    let login = accounts::identity()?;
    let secret = accounts::SESSION.scope(login.clone(), accounts::token()).await?;
    let key = Key::new(&repo, secret.as_deref());
    let gate = CACHE.lock().unwrap().gate(&key);
    let guard = gate.lock().await;
    let cached = CACHE.lock().unwrap().get(&key, &scope);
    let mut project = match cached {
        Some(p) => p,
        None => {
            let c = client()?;
            let mut p = load(&repo, &scope, |path| {
                // Keep a single identity across all pages, even during an account switch.
                let mut req = c.get(format!("https://api.github.com/repos/{path}"));
                if let Some(t) = &secret {
                    req = req.bearer_auth(t);
                }
                let identity = login.clone();
                async move { accounts::SESSION.scope(identity, accounts::json_page(req, &path)).await }
            })
            .await?;
            // Only a single pinned snapshot, never one tree request per release.
            if let [release] = p.releases.as_slice() {
                if release.tag == "no-published-release" {
                    if let Some(a) = release.files.iter().find(|a| a.source) {
                        p.source_info = tokio::time::timeout(
                            Duration::from_secs(6),
                            accounts::SESSION.scope(login.clone(), estimate::lookup(&c, &a.url)),
                        ).await.ok().flatten();
                    }
                }
            }
            CACHE.lock().unwrap().insert(key, scope, &p);
            p
        }
    };
    drop(guard);
    ensure!(
        accounts::identity()? == login && accounts::token().await? == secret,
        "Account changed. Analyze the repository again."
    );
    project.repo = repo;
    (project.free, project.existing) = preview_destination(dir)?;
    Ok(project)
}

fn asset(a: &Value, private: bool) -> Asset {
    Asset {
        name: s(a, "name"),
        url: s(
            a,
            if private {
                "url"
            } else {
                "browser_download_url"
            },
        ),
        size: a["size"].as_u64().unwrap_or(0),
        digest: s(a, "digest"),
        source: false,
        selected: false,
    }
}

fn source(repo: &str, reference: &str, name: String) -> Asset {
    Asset {
        name,
        url: format!(
            "https://api.github.com/repos/{repo}/zipball/{}",
            segment(reference)
        ),
        size: 0,
        digest: String::new(),
        source: true,
        selected: false,
    }
}

async fn release<F, Fut>(repo: &str, v: &Value, private: bool, get: &mut F) -> Result<Release>
where
    F: FnMut(String) -> Fut,
    Fut: Future<Output = Result<(Value, bool)>>,
{
    let tag = s(v, "tag_name");
    ensure!(
        !tag.is_empty() && v["draft"] == false,
        "Missing published release"
    );
    let mut files = Vec::new();
    if let Some(assets) = v["assets"].as_array() {
        // Embedded assets are part of the release object, not a 30-item page.
        files.reserve(assets.len() + 1);
        files.extend(assets.iter().map(|a| asset(a, private)));
    } else {
        let id = v["id"].as_u64().context("Missing release ID")?;
        for page in 1.. {
            let (data, more) = get(format!(
                "{repo}/releases/{id}/assets?per_page=100&page={page}"
            ))
            .await?;
            let assets = data.as_array().context("Invalid assets page")?;
            files.extend(assets.iter().map(|a| asset(a, private)));
            if !more || assets.is_empty() {
                break;
            }
        }
    }
    files.push(source(repo, &tag, format!("Source-{}.zip", safe(&tag))));
    Ok(Release {
        direct: false,
        latest: false,
        tag,
        date: s(v, "published_at"),
        pre: v["prerelease"] == true,
        body: s(v, "body"),
        files,
    })
}

async fn load<F, Fut>(repo: &str, scope: &Scope, mut get: F) -> Result<Project>
where
    F: FnMut(String) -> Fut,
    Fut: Future<Output = Result<(Value, bool)>>,
{
    let (info, _) = get(repo.to_owned()).await?;
    let branch = s(&info, "default_branch");
    let private = info["private"] == true;
    let mut releases = vec![];
    match scope {
        Scope::Tag(tag) => {
            let (data, _) = get(format!("{repo}/releases/tags/{}", segment(tag))).await?;
            let item = release(repo, &data, private, &mut get).await?;
            ensure!(&item.tag == tag, "Unknown release tag");
            releases.push(item);
        }
        Scope::Latest => {
            match get(format!("{repo}/releases/latest")).await {
                Ok((data, _)) => {
                    let mut item = release(repo, &data, private, &mut get).await?;
                    ensure!(!item.pre, "No stable release");
                    item.latest = true;
                    releases.push(item);
                }
                Err(e) if e.to_string().starts_with("GitHub 404 ·") => {
                    // A source snapshot is appropriate only for repositories
                    // with no published releases, never for a prerelease-only project.
                    for page in 1.. {
                        let (data, more) =
                            get(format!("{repo}/releases?per_page=100&page={page}")).await?;
                        let list = data.as_array().context("Missing releases")?;
                        ensure!(
                            !list.iter().any(|r| r["draft"] == false),
                            "No stable release"
                        );
                        if !more || list.is_empty() {
                            break;
                        }
                    }
                }
                Err(e) => return Err(e),
            }
        }
        Scope::All => {
            let mut seen = std::collections::HashSet::new();
            for page in 1.. {
                let (data, more) = get(format!("{repo}/releases?per_page=100&page={page}")).await?;
                let list = data.as_array().context("Missing releases")?;
                for item in list.iter().filter(|v| v["draft"] == false) {
                    if seen.insert(s(item, "tag_name")) {
                        releases.push(release(repo, item, private, &mut get).await?);
                    }
                }
                if !more || list.is_empty() {
                    break;
                }
            }
            releases.sort_by(|a, b| b.date.cmp(&a.date));
            // This optional badge is distinct from ordering by publication date.
            // Do not wait for a reset once the final page used the last credit.
            if releases.iter().any(|r| !r.pre) && !accounts::cooling_down() {
                if let Ok((data, _)) = get(format!("{repo}/releases/latest")).await {
                    let latest = s(&data, "tag_name");
                    if let Some(r) = releases.iter_mut().find(|r| r.tag == latest) {
                        r.latest = true;
                    }
                }
            }
        }
    }
    if releases.is_empty() {
        ensure!(!branch.is_empty(), "Missing default branch");
        let (head, _) = get(format!("{repo}/commits/{}", segment(&branch))).await?;
        let sha = s(&head, "sha");
        ensure!(!sha.is_empty(), "No source snapshot");
        releases.push(Release {
            direct: false,
            tag: "no-published-release".into(),
            date: s(&head["commit"]["committer"], "date"),
            pre: false,
            latest: false,
            body: format!("Source snapshot · {branch} · {sha}"),
            files: vec![source(repo, &sha, "Source.zip".into())],
        })
    }
    Ok(Project {
        source_info: None,
        repo: repo.into(),
        branch,
        home: s(&info, "homepage"),
        releases,
        free: 0,
        existing: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;

    fn row(tag: &str) -> Value {
        json!({"tag_name":tag,"draft":false,"assets":[],"prerelease":false})
    }

    #[tokio::test]
    async fn hundreds_of_releases_do_not_trigger_per_release_requests() -> Result<()> {
        let mut requests = Vec::new();
        let p = load("a/b", &Scope::All, |path| {
            requests.push(path.clone());
            let result = match path.as_str() {
                "a/b" => (json!({"private":true}), false),
                "a/b/releases/latest" => (row("r123"),false),
                "a/b/releases?per_page=100&page=1" | "a/b/releases?per_page=100&page=2" => {
                    let more = path.ends_with('1');
                    let first= if more {0} else {100};
                    let rows=(first..first+100).map(|i| {
                        let mut record=row(&format!("r{i}"));
                        record["assets"]=Value::Array(vec![json!({"name":"a.zip","url":"private","browser_download_url":"public"}); 40]);
                        record
                    }).collect();
                    (Value::Array(rows),more)
                },
                _=>panic!("Unexpected request {path}"),
            };
            ready(Ok(result))
        }).await?;
        assert_eq!(requests.len(), 4);
        assert_eq!(p.releases.len(), 200);
        assert!(p.releases.iter().any(|r| r.latest && r.tag == "r123"));
        assert!(p
            .releases
            .iter()
            .all(|r| r.files.len() == 41 && r.files[0].url == "private" && r.files[40].source));
        Ok(())
    }

    #[tokio::test]
    async fn latest_and_exact_tag_each_need_only_two_calls() -> Result<()> {
        for (url, latest, path, tag) in [
            ("a/b", true, "a/b/releases/latest", "v2"),
            (
                "https://github.com/a/b/releases/latest",
                false,
                "a/b/releases/latest",
                "v2",
            ),
            (
                "a/b/releases/tag/v%2F1+dev?x=1",
                true,
                "a/b/releases/tags/v%2F1+dev",
                "v/1+dev",
            ),
        ] {
            let (repo, scope) = query(url, latest)?;
            let mut calls = Vec::new();
            let p = load(&repo, &scope, |key| {
                calls.push(key.clone());
                ready(Ok((if key == repo { json!({}) } else { row(tag) }, false)))
            })
            .await?;
            assert_eq!(calls, ["a/b", path]);
            assert_eq!(p.releases[0].tag, tag);
            assert_eq!(p.releases[0].latest, scope == Scope::Latest);
        }
        assert!(query("a/b/releases/tag/%2e%2e", false).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn absent_embedded_assets_follow_only_the_next_links() -> Result<()> {
        let p = load("a/b", &Scope::Latest, |path| {
            ready(Ok(match path.as_str() {
                "a/b" => (json!({}), false),
                "a/b/releases/latest" => (json!({"id":7,"tag_name":"v2","draft":false}), false),
                "a/b/releases/7/assets?per_page=100&page=1" => (json!([{"name":"one"}]), true),
                "a/b/releases/7/assets?per_page=100&page=2" => (json!([{"name":"two"}]), false),
                _ => panic!("Unexpected request {path}"),
            }))
        })
        .await?;
        assert_eq!(p.releases[0].files.len(), 3);
        assert_eq!(p.releases[0].files[1].name, "two");
        Ok(())
    }

    #[tokio::test]
    async fn no_release_snapshot_never_substitutes_for_a_missing_tag() -> Result<()> {
        let get = |path: String| {
            ready(match path.as_str() {
                "a/b" => Ok((json!({"default_branch":"main"}), false)),
                "a/b/releases?per_page=100&page=1" => Ok((json!([]), false)),
                "a/b/commits/main" => Ok((json!({"sha":"abc"}), false)),
                _ => Err(anyhow::anyhow!("GitHub 404 · missing")),
            })
        };
        let p = load("a/b", &Scope::Latest, get).await?;
        assert_eq!(p.releases[0].tag, "no-published-release");
        assert!(load("a/b", &Scope::Tag("missing".into()), get)
            .await
            .is_err());
        Ok(())
    }

    #[test]
    fn cache_expires_and_is_partitioned_by_credential_and_scope() {
        let a = Key::new("A/b", Some("first"));
        let b = Key::new("a/B", Some("second"));
        let anonymous = Key::new("a/b", None);
        let mut c = Cache::default();
        assert!(Arc::ptr_eq(&c.gate(&a), &c.gate(&a)));
        assert!(!Arc::ptr_eq(&c.gate(&a), &c.gate(&b)));
        let project = Project {
            source_info: None,
            repo: "A/b".into(),
            branch: "main".into(),
            home: String::new(),
            releases: vec![],
            free: 0,
            existing: vec![],
        };
        c.insert(a.clone(), Scope::Latest, &project);
        assert!(c.get(&a, &Scope::Latest).is_some());
        assert!(c.get(&a, &Scope::All).is_none());
        assert!(c.get(&b, &Scope::Latest).is_none());
        assert!(c.get(&anonymous, &Scope::Latest).is_none());
        c.entries[0].timestamp -= TTL;
        assert!(c.get(&a, &Scope::Latest).is_none());
    }
}
