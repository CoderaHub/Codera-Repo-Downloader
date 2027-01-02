//! GitHub sign-in and quota handling. Only account names and the short-lived
//! human verification code are sent back to WebView2.
use super::*;
use reqwest::{RequestBuilder, Response};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

// Public registration of the desktop client. Forks replace both values here.
const OAUTH_CLIENT_ID: &str = "Ov23lik3vMPI99nWvsDM";
const OAUTH_APP_NAME: &str = "Codera Repo Downloader";

fn client_identity(custom: Option<&str>) -> Result<String> {
    let id = custom.map(str::trim).filter(|v| !v.is_empty()).unwrap_or(OAUTH_CLIENT_ID);
    ensure!((6..=100).contains(&id.len())
        && id.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c)),
        "Invalid client ID");
    Ok(id.to_owned())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(windows)]
#[path = "protection.rs"]
pub(crate) mod protection;
#[path = "renewal.rs"]
mod renewal;

pub(super) fn start_renewal() {
    renewal::start();
}

#[cfg(all(windows, not(test)))]
mod vault {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    // Generic credentials are scoped to this Windows user, persisted on this machine.
    const GENERIC: u32 = 1;
    const LOCAL_MACHINE: u32 = 2;
    const PREFIX: &str = "GitHubReleaseArchivist/";
    #[repr(C)]
    struct Credential {
        flags: u32,
        kind: u32,
        target: *mut u16,
        comment: *mut u16,
        last_written: [u32; 2],
        size: u32,
        blob: *mut u8,
        persist: u32,
        attribute_count: u32,
        attributes: *mut c_void,
        alias: *mut u16,
        user: *mut u16,
    }
    #[link(name = "Advapi32")]
    extern "system" {
        fn CredReadW(target: *const u16, kind: u32, flags: u32, out: *mut *mut Credential) -> i32;
        fn CredWriteW(cred: *const Credential, flags: u32) -> i32;
        fn CredEnumerateW(
            filter: *const u16,
            flags: u32,
            count: *mut u32,
            out: *mut *mut *mut Credential,
        ) -> i32;
        fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        fn CredFree(p: *mut c_void);
    }
    struct Allocation(*mut c_void);
    impl Drop for Allocation {
        fn drop(&mut self) {
            unsafe { CredFree(self.0) }
        }
    }
    fn wide(v: &str) -> Vec<u16> {
        v.encode_utf16().chain(Some(0)).collect()
    }
    fn target(key: &str) -> Vec<u16> {
        wide(&format!("{PREFIX}{key}"))
    }
    fn found(ok: i32) -> Result<bool> {
        if ok != 0 {
            return Ok(true);
        }
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() == Some(1168) {
            return Ok(false);
        }
        Err(e).context("Windows Credential Manager unavailable")
    }
    pub fn read(key: &str) -> Result<Option<String>> {
        let name = target(key);
        let mut ptr = null_mut();
        // CredReadW owns all pointers through its single allocation.
        unsafe {
            if !found(CredReadW(name.as_ptr(), GENERIC, 0, &mut ptr))? {
                return Ok(None);
            }
            let _guard = Allocation(ptr.cast());
            let c = &*ptr;
            ensure!(
                !c.blob.is_null() && (1..=2560).contains(&c.size),
                "Invalid credential"
            );
            let bytes = std::slice::from_raw_parts(c.blob, c.size as usize);
            protection::unseal(key, bytes).map(Some)
        }
    }
    pub fn write(key: &str, user: &str, value: &str) -> Result<()> {
        ensure!(
            (1..=2560).contains(&value.len()),
            "Invalid credential length"
        );
        let value = protection::seal(key, value)?;
        let mut name = target(key);
        let mut username = wide(user);
        let c = Credential {
            flags: 0,
            kind: GENERIC,
            target: name.as_mut_ptr(),
            comment: null_mut(),
            last_written: [0; 2],
            size: value.len() as u32,
            blob: value.as_ptr() as *mut u8,
            persist: LOCAL_MACHINE,
            attribute_count: 0,
            attributes: null_mut(),
            alias: null_mut(),
            user: username.as_mut_ptr(),
        };
        if unsafe { CredWriteW(&c, 0) } == 0 {
            return Err(std::io::Error::last_os_error()).context("Could not save credential");
        }
        Ok(())
    }
    pub fn delete(key: &str) -> Result<()> {
        let name = target(key);
        found(unsafe { CredDeleteW(name.as_ptr(), GENERIC, 0) })?;
        Ok(())
    }
    pub fn list() -> Result<Vec<String>> {
        let filter = target("account/*");
        let mut count = 0;
        let mut ptr = null_mut();
        let mut users = Vec::new();
        unsafe {
            if !found(CredEnumerateW(filter.as_ptr(), 0, &mut count, &mut ptr))? {
                return Ok(users);
            }
            let _guard = Allocation(ptr.cast());
            for &item in std::slice::from_raw_parts(ptr, count as usize) {
                if (*item).kind != GENERIC || (*item).user == null_mut() {
                    continue;
                }
                let p = (*item).user;
                let mut len = 0;
                while len < 100 && *p.add(len) != 0 {
                    len += 1
                }
                let name = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                if valid_login(&name) {
                    users.push(name)
                }
            }
        }
        users.sort_unstable();
        users.dedup();
        Ok(users)
    }
    pub fn open_device() -> Result<()> {
        #[link(name = "Shell32")]
        extern "system" {
            fn ShellExecuteW(
                window: *mut c_void,
                verb: *const u16,
                file: *const u16,
                args: *const u16,
                dir: *const u16,
                show: i32,
            ) -> isize;
        }
        let link = wide("https://github.com/login/device");
        let code = unsafe { ShellExecuteW(null_mut(), null(), link.as_ptr(), null(), null(), 1) };
        ensure!(
            code > 32,
            "Open https://github.com/login/device in your browser"
        );
        Ok(())
    }
}

#[cfg(test)]
mod vault {
    use super::*;
    use std::{cell::RefCell, collections::BTreeMap};
    thread_local! {
        static USERS: RefCell<BTreeMap<String, String>> = RefCell::new(BTreeMap::new());
    }
    pub fn read(key: &str) -> Result<Option<String>> {
        Ok(USERS.with(|users| users.borrow().get(key).cloned()))
    }
    pub fn write(key: &str, _: &str, value: &str) -> Result<()> {
        USERS.with(|users| users.borrow_mut().insert(key.to_owned(), value.to_owned()));
        Ok(())
    }
    pub fn delete(key: &str) -> Result<()> {
        USERS.with(|users| users.borrow_mut().remove(key));
        Ok(())
    }
    pub fn list() -> Result<Vec<String>> {
        Ok(USERS.with(|users| users.borrow().keys()
            .filter_map(|k| k.strip_prefix("account/").map(str::to_owned)).collect()))
    }
    pub fn open_device() -> Result<()> { bail!("Disabled during tests") }
}

#[cfg(all(not(windows), not(test)))]
mod vault {
    use super::*;
    pub fn read(_: &str) -> Result<Option<String>> {
        Ok(None)
    }
    pub fn write(_: &str, _: &str, _: &str) -> Result<()> {
        bail!("Windows Credential Manager required")
    }
    pub fn delete(_: &str) -> Result<()> {
        bail!("Windows Credential Manager required")
    }
    pub fn list() -> Result<Vec<String>> {
        Ok(vec![])
    }
    pub fn open_device() -> Result<()> {
        bail!("Visit https://github.com/login/device")
    }
}

fn valid_login(login: &str) -> bool {
    !login.is_empty()
        && login.len() <= 100
        && login
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn account_key(login: &str) -> Result<String> {
    ensure!(valid_login(login), "Invalid GitHub account");
    Ok(format!("account/{login}"))
}
fn active() -> Result<String> {
    Ok(vault::read("active")?.unwrap_or_default())
}
fn env_token() -> Option<String> {
    std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
}
// A release keeps its initial identity through retries and concurrent files.
// Never serialize this value in a job, queue, error message or report.
tokio::task_local! {
    pub(super) static SESSION: String;
}
tokio::task_local! {
    pub(super) static MANUAL_PREVIEW: ();
}

// Decide at the point of waiting. Switching accounts clears the shared quota
// and must never leave a manual preview asleep on the old account's timer.
fn quota_delay(until: u64, at: u64) -> Result<u64> {
    let wait = until.saturating_sub(at).min(86400);
    if wait > 0 && MANUAL_PREVIEW.try_with(|_| ()).is_ok() {
        bail!("quota-until:{until}");
    }
    Ok(wait)
}
pub(super) fn identity() -> Result<String> {
    SESSION.try_with(Clone::clone).map_or_else(|_| active(), Ok)
}
pub(super) async fn token() -> Result<Option<String>> {
    let login = identity()?;
    if login.is_empty() {
        return Ok(env_token());
    }
    // Bind jobs to the account, not an expiring or revoked secret.
    renewal::refresh(&login, false).await?;
    Ok(Some(renewal::token(&login)?))
}
pub(super) async fn has_token() -> Result<bool> {
    Ok(token().await?.is_some())
}
pub(super) async fn git_header() -> Result<Option<String>> {
    // Use reqwest's Basic encoder. Pass the header to Git through process-local
    // environment variables, never command arguments or persisted config.
    let Some(secret) = token().await? else {
        return Ok(None);
    };
    let request = client()?
        .get("https://github.com")
        .basic_auth("x-access-token", Some(secret))
        .build()?;
    Ok(Some(format!(
        "Authorization: {}",
        request.headers()[reqwest::header::AUTHORIZATION].to_str()?
    )))
}
fn api_origin(u: &Url) -> bool {
    u.scheme() == "https"
        && u.host_str() == Some("api.github.com")
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
}
pub(super) async fn get(c: &Client, url: &str) -> Result<RequestBuilder> {
    let u = Url::parse(url)?;
    let mut req = c.get(u.clone());
    if api_origin(&u) {
        if let Some(secret) = token().await? {
            req = req.bearer_auth(secret)
        }
        if u.path().contains("/releases/assets/") {
            req = req.header("Accept", "application/octet-stream");
        }
    }
    Ok(req)
}

// Invalidate only the session actually rejected by GitHub. An old response must
// never disconnect a freshly rotated credential or a newly selected account.
pub(super) async fn send(req: RequestBuilder) -> reqwest::Result<Response> {
    let attempt = req.try_clone();
    let res = req.send().await.map_err(|e| e.without_url())?;
    if res.status() == 401 && api_origin(res.url()) {
        if let (Ok(login), Some(request)) = (identity(), attempt.and_then(|q| q.build().ok())) {
            if !login.is_empty() && api_origin(request.url()) {
                if let Some(rejected) = request.headers().get("authorization")
                    .and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")) {
                    let _ = renewal::invalidate(&login, rejected);
                }
            }
        }
    }
    Ok(res)
}

#[derive(Clone, Default, Serialize)]
struct Quota {
    limit: u64,
    remaining: u64,
    reset: u64,
    until: u64,
    reason: String,
    resource: String,
    observed: u64,
}
static QUOTA: Mutex<Option<Quota>> = Mutex::new(None);
pub(super) fn long_wait() -> Option<u64> {
    let until = QUOTA.lock().unwrap().as_ref()?.until;
    (until > now() + 30).then_some(until)
}
// Reserve the final API calls for required requests such as source archives.
// A release report may omit the optional commit lookup, never its file checksums.
pub(super) fn skip_optional_request() -> bool {
    let at = now();
    QUOTA.lock().unwrap().as_ref().is_some_and(|q| {
        q.until > at || (q.reset > at && q.remaining <= (q.limit / 10).clamp(2, 10))
    })
}

pub(super) fn cooling_down() -> bool {
    QUOTA.lock().unwrap().as_ref().is_some_and(|q| q.until > now())
}

impl Quota {
    // A successful request can consume the final credit. Respect its reset
    // immediately instead of sending an extra request just to receive a 403.
    fn observe(&mut self, limit: u64, remaining: u64, reset: u64, resource: &str, at: u64) {
        if !resource.is_empty() && resource != "core" {
            return;
        }
        if reset == self.reset && self.observed > 0 && self.until > at && self.remaining == 0 {
            // A slower parallel response from the same window cannot restore credit.
            return;
        }
        self.limit = limit;
        self.remaining = remaining;
        self.reset = reset;
        self.resource = "core".into();
        self.observed = at;
        if remaining == 0 && reset > at && reset > self.until {
            self.until = reset.min(at.saturating_add(86400));
            self.reason = "primary".into();
        } else if self.until <= at {
            self.until = 0;
            self.reason.clear();
        }
    }
}

fn update_quota(r: &Response, wait: Option<u64>, reason: &str) {
    if !api_origin(r.url()) || SESSION.try_with(|saved| active().as_ref().ok() != Some(saved)).unwrap_or(false) {
        return;
    }
    let header = |k: &str| {
        r.headers()
            .get(k)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
    };
    let num = |k: &str| header(k).parse::<u64>().ok();
    let mut state = QUOTA.lock().unwrap();
    let q = state.get_or_insert_with(Default::default);
    if let (Some(limit), Some(remaining), Some(reset)) = (
        num("x-ratelimit-limit"), num("x-ratelimit-remaining"), num("x-ratelimit-reset"),
    ) {
        q.observe(limit, remaining, reset, header("x-ratelimit-resource"), now());
    }
    if let Some(seconds) = wait {
        q.until = q.until.max(now().saturating_add(seconds));
        q.reason = reason.into();
    } else if q.until <= now() {
        q.until = 0;
        q.reason.clear();
    }
}
fn classify(
    status: u16,
    delay: Option<u64>,
    remaining_zero: bool,
    reason: &str,
    attempt: u32,
) -> Option<(u64, &'static str)> {
    if !matches!(status, 403 | 429) {
        return None;
    }
    let msg = reason.to_ascii_lowercase();
    if status == 403
        && !remaining_zero
        && delay.is_none()
        && !msg.contains("rate limit")
        && !msg.contains("abuse detection")
    {
        return None;
    }
    let primary = remaining_zero || msg.contains("api rate limit exceeded");
    let wait = delay.unwrap_or(60u64 << attempt.min(5)).clamp(1, 86400);
    Some((wait, if primary { "primary" } else { "secondary" }))
}
async fn problem(r: Response, attempt: u32) -> (String, Option<u64>) {
    let code = r.status().as_u16();
    let delay = super::transfer::rate_delay(&r);
    let exhausted = r
        .headers()
        .get("x-ratelimit-remaining")
        .is_some_and(|v| v == "0");
    let sso = r.headers().contains_key("x-github-sso");
    let mut r = r;
    let mut bytes = Vec::new();
    while let Ok(Some(chunk)) = r.chunk().await {
        if bytes.len() + chunk.len() > 16384 {
            break;
        }
        bytes.extend_from_slice(&chunk)
    }
    let msg = serde_json::from_slice::<Value>(&bytes)
        .map(|v| s(&v, "message"))
        .unwrap_or_default();
    let limit = classify(code, delay, exhausted, &msg, attempt);
    if let Some((secs, kind)) = limit {
        update_quota(&r, Some(secs), kind);
        return (format!("{kind} rate limit"), Some(secs));
    }
    update_quota(&r, None, "");
    let detail = match code {
        401 => "Authentication failed. Check the active account or token.",
        403 if sso => "Organization SSO authorization required.",
        403 => "Access denied. Check repository permissions and organization policy.",
        404 => "Resource missing or private. Check the active account.",
        _ => "GitHub request failed.",
    };
    // The server body is only for classifying quotas. It can echo request data.
    (detail.to_owned(), None)
}
pub(super) async fn download_response(r: Response) -> Result<Response> {
    let code = r.status().as_u16();
    if matches!(code, 200 | 206) {
        update_quota(&r, None, "");
        return Ok(r);
    }
    let delay = super::transfer::rate_delay(&r);
    let (reason, wait) = problem(r, 0).await;
    if let Some(seconds) = wait {
        bail!("wait {seconds}")
    }
    if matches!(code, 408 | 425 | 500..=599) {
        if let Some(seconds) = delay {
            bail!("wait {seconds}")
        }
        bail!("retry HTTP {code}")
    }
    bail!("HTTP {code} · {reason}")
}
pub(super) async fn json_request(req: RequestBuilder, key: &str) -> Result<Value> {
    Ok(json_page(req, key).await?.0)
}

// GitHub supplies a next link only when another page exists. Never follow
// the URL itself: callers generate the next request on the same API origin.
pub(super) async fn json_page(req: RequestBuilder, key: &str) -> Result<(Value, bool)> {
    let request=req.try_clone().context("Invalid API request")?.build()?;
    let github=api_origin(request.url());
    // A short-lived validator cache for public, anonymous repository metadata only.
    // A private session must never read a prior account's response.
    type CachedPage=(String,std::time::Instant,reqwest::header::HeaderValue,Vec<u8>,bool);
    static PAGES:std::sync::Mutex<std::collections::VecDeque<CachedPage>>=
        std::sync::Mutex::new(std::collections::VecDeque::new());
    let public=github && request.method()==reqwest::Method::GET &&
        request.url().path().starts_with("/repos/") &&
        !request.headers().contains_key(reqwest::header::AUTHORIZATION);
    let cached=if public {
        let mut pages=PAGES.lock().unwrap();
        pages.retain(|p|p.1.elapsed()<Duration::from_secs(600));
        pages.iter().find(|p|p.0==request.url().as_str()).cloned()
    } else {None};
    for attempt in 0..5u32 {
        if github {
            let until = QUOTA.lock().unwrap().as_ref().map_or(0, |q| q.until);
            let wait = quota_delay(until, now())?;
            if wait > 0 {
                tokio::time::sleep(Duration::from_secs(wait)).await;
            }
        }
        let mut outgoing=req.try_clone().context("Invalid API request")?;
        if let Some(page)=&cached {
            outgoing=outgoing.header(reqwest::header::IF_NONE_MATCH,page.2.clone());
        }
        let r = match send(outgoing).await {
            Ok(r) => r,
            Err(e) if attempt == 4 => return Err(e.without_url().into()),
            Err(_) => {
                tokio::time::sleep(Duration::from_secs(1 << attempt)).await;
                continue;
            }
        };
        if r.status().as_u16()==304 && r.url()==request.url() {
            if let Some(page)=&cached {
                update_quota(&r,None,"");
                return Ok((serde_json::from_slice(&page.3)?,page.4));
            }
        }
        if r.status().is_success() {
            update_quota(&r, None, "");
            let more = r.headers().get_all(reqwest::header::LINK).iter().any(|h| {
                h.to_str().is_ok_and(|text| text.contains("rel=\"next\""))
            });
            let cacheable = public && r.url()==request.url() && !r.headers().get("cache-control")
                .and_then(|h|h.to_str().ok()).is_some_and(|v|v.contains("no-store")||v.contains("private"));
            let tag = r.headers().get("etag").cloned();
            // A disconnect may arrive after the successful HTTP headers.
            // Only replay reads. Never cache or parse a partial response.
            let retry = request.method()==reqwest::Method::GET && attempt < 4;
            let bytes = match r.bytes().await {
                Ok(bytes) => bytes,
                Err(_) if retry => {
                    tokio::time::sleep(Duration::from_secs(1 << attempt)).await;
                    continue;
                }
                Err(e) => return Err(e.without_url().into()),
            };
            let value = match serde_json::from_slice(&bytes) {
                Err(e) if retry && e.is_eof() => {
                    tokio::time::sleep(Duration::from_secs(1 << attempt)).await;
                    continue;
                }
                value => value?,
            };
            if cacheable && bytes.len()<=256*1024 {
                if let Some(tag)=tag {
                    let mut pages=PAGES.lock().unwrap();
                    pages.retain(|p|p.0!=request.url().as_str());
                    if pages.len()>=8 { pages.pop_front(); }
                    pages.push_back((request.url().to_string(),std::time::Instant::now(),tag,bytes.to_vec(),more));
                }
            }
            return Ok((value,more));
        }
        let code = r.status().as_u16();
        let delay = super::transfer::rate_delay(&r);
        let (reason, limit) = problem(r, attempt).await;
        let wait = match limit {
            Some(w) => {
                let at = now();
                quota_delay(at.saturating_add(w), at)?
            }
            None if matches!(code, 408 | 425 | 500..=599) => {
                delay.unwrap_or(1 << attempt).clamp(1, 86400)
            }
            None => bail!("GitHub {code} · {key} · {reason}"),
        };
        if attempt == 4 {
            bail!("GitHub {code} · {key} · {reason} · retry after {wait}s")
        }
        tokio::time::sleep(Duration::from_secs(wait)).await;
    }
    bail!("GitHub retries exhausted")
}

#[tauri::command]
pub async fn limits(refresh: bool) -> Result<Value, String> {
    let result: Result<Value> = async {
        let snapshot = QUOTA.lock().unwrap().clone().unwrap_or_default();
        if !refresh || snapshot.until > now() {
            return Ok(json!(snapshot));
        }
        let owner = active()?;
        let req = SESSION.scope(owner.clone(), get(&client()?, "https://api.github.com/rate_limit")).await?;
        let r = SESSION.scope(owner.clone(), send(req)).await?;
        ensure!(active()? == owner, "Account changed");
        if !r.status().is_success() {
            let code = r.status().as_u16();
            let (reason, wait) = SESSION.scope(owner.clone(), problem(r, 0)).await;
            if wait.is_none() {
                bail!("GitHub {code} · {reason}")
            }
        } else {
            SESSION.sync_scope(owner.clone(), || update_quota(&r, None, ""));
            let data = r.json::<Value>().await?;
            let core = &data["resources"]["core"];
            if let (Some(limit), Some(remaining), Some(reset)) = (
                core["limit"].as_u64(),
                core["remaining"].as_u64(),
                core["reset"].as_u64(),
            ) {
                let mut q = QUOTA.lock().unwrap();
                ensure!(active()? == owner, "Account changed");
                q.get_or_insert_with(Default::default)
                    .observe(limit, remaining, reset, "core", now());
            }
        }
        Ok(json!(QUOTA.lock().unwrap().clone().unwrap_or_default()))
    }
    .await;
    result.map_err(|e| e.to_string())
}

fn session_client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("Codera-Repo-Downloader/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}
async fn save(client_id: &str, grant: &Value, received: u64) -> Result<String> {
    let secret = grant["access_token"].as_str().context("Invalid grant")?;
    ensure!(
        (1..=2560).contains(&secret.len()) && secret.bytes().all(|b| b.is_ascii_graphic()),
        "Invalid token"
    );
    let r = session_client()?
        .get("https://api.github.com/user")
        .bearer_auth(secret)
        .send()
        .await?;
    if !r.status().is_success() {
        let code = r.status().as_u16();
        let (reason, _) = problem(r, 0).await;
        bail!("GitHub {code} · {reason}")
    }
    let user = s(&r.json::<Value>().await?, "login");
    let mut value = grant.clone();
    for key in ["expires_in", "refresh_token_expires_in"] {
        if let Some(life) = value[key].as_u64() {
            let left = life.saturating_sub(now().saturating_sub(received));
            ensure!(left > 0, "Sign in again");
            value[key] = json!(left);
        }
    }
    renewal::save(&user, client_id, &value)?;
    vault::write("active", &user, &user)?;
    *QUOTA.lock().unwrap() = None;
    Ok(user)
}
#[tauri::command]
pub async fn account(action: String, value: Option<String>) -> Result<Value, String> {
    let result: Result<Value> = async {
        let value = value.as_deref().unwrap_or_default().trim();
        match action.as_str() {
            "list" => {}
            "add" => {
                save("", &json!({"access_token":value}), now()).await?;
            }
            "select" => {
                if value.is_empty() {
                    vault::delete("active")?
                } else {
                    ensure!(
                        vault::read(&account_key(value)?)?.is_some(),
                        "Unknown account"
                    );
                    vault::write("active", value, value)?
                }
                *QUOTA.lock().unwrap() = None;
            }
            "remove" => {
                account_key(value)?;
                if active()?.eq_ignore_ascii_case(value) {
                    vault::delete("active")?;
                    *QUOTA.lock().unwrap() = None;
                }
                renewal::remove(value)?;
            }
            _ => bail!("Unknown action"),
        }
        let users = vault::list()?;
        let mut sessions = serde_json::Map::new();
        for login in &users {
            let status = renewal::status(login).unwrap_or_else(|_| json!({"needsLogin":true}));
            sessions.insert(login.clone(), status);
        }
        Ok(json!({"users":users,"active":active()?,"env":env_token().is_some(),"sessions":sessions,"oauthName":OAUTH_APP_NAME,"oauthClientId":OAUTH_CLIENT_ID}))
    }
    .await;
    result.map_err(|e| e.to_string())
}

struct Device {
    client_id: String,
    code: String,
    user_code: String,
    expires: u64,
    interval: u64,
    next: u64,
    // A successful device grant is single-use. Retry /user without redeeming it again.
    grant: Option<(Value, u64)>,
}
static DEVICE: tokio::sync::Mutex<Option<Device>> = tokio::sync::Mutex::const_new(None);
async fn exchange(path: &str, fields: &[(&str, &str)]) -> Result<Value> {
    let response = session_client()?
        .post(format!("https://github.com/login/{path}"))
        .header("Accept", "application/json")
        .form(fields)
        .send()
        .await?;
    ensure!(
        response.status().is_success(),
        "GitHub OAuth returned {}",
        response.status()
    );
    Ok(response.json().await?)
}
fn pending(d: &Device) -> Value {
    json!({"code":d.user_code,"expires":d.expires,"next":d.next})
}
#[tauri::command]
pub async fn oauth(
    action: String,
    client_id: Option<String>,
    private: Option<bool>,
) -> Result<Value, String> {
    let result: Result<Value> = async {
        let mut device = DEVICE.lock().await;
        match action.as_str() {
            "open" => {
                vault::open_device()?;
                return Ok(Value::Null);
            }
            "cancel" => {
                *device = None;
                return Ok(Value::Null);
            }
            "start" => {
                let id = client_identity(client_id.as_deref())?;
                let scope = if private == Some(true) { "repo offline_access" } else { "offline_access" };
                let v = exchange("device/code", &[("client_id", &id), ("scope", scope)]).await?;
                let code = s(&v, "device_code");
                let user_code = s(&v, "user_code");
                ensure!(
                    !code.is_empty() && !user_code.is_empty(),
                    "Check OAuth client ID and enable device flow in GitHub."
                );
                let interval = v["interval"].as_u64().unwrap_or(5).clamp(5, 900);
                let d = Device {
                    client_id: id,
                    code,
                    user_code,
                    expires: now() + v["expires_in"].as_u64().unwrap_or(900).min(3600),
                    interval,
                    next: now() + interval,
                    grant: None,
                };
                let data = pending(&d);
                *device = Some(d);
                return Ok(data);
            }
            "status" if device.is_none() => return Ok(Value::Null),
            "status" | "poll" => {}
            _ => bail!("Unknown action"),
        }
        let d = device.as_mut().context("No pending sign-in")?;
        if d.expires <= now() {
            *device = None;
            bail!("Code expired. Start again.")
        }
        if action == "status" || now() < d.next {
            return Ok(pending(d));
        }
        d.next = now() + d.interval;
        if let Some((grant, received)) = &d.grant {
            let user = save(&d.client_id, grant, *received).await?;
            *device = None;
            return Ok(json!({"user":user}));
        }
        let v = exchange(
            "oauth/access_token",
            &[
                ("client_id", &d.client_id),
                ("device_code", &d.code),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ],
        )
        .await?;
        let error = s(&v, "error");
        match error.as_str() {
            "authorization_pending" => {}
            "slow_down" => {
                d.interval = (d.interval + 5)
                    .max(v["interval"].as_u64().unwrap_or_default())
                    .min(900);
            }
            "" => {
                let grant = s(&v, "access_token");
                if grant.is_empty() {
                    *device = None;
                    bail!("GitHub did not return a token")
                }
                let (grant, received) = d.grant.insert((v, now()));
                let user = save(&d.client_id, grant, *received).await?;
                *device = None;
                return Ok(json!({"user":user}));
            }
            _ => {
                *device = None;
                let reason = match error.as_str() {
                    "access_denied" => "access_denied",
                    "expired_token" => "expired_token",
                    "device_flow_disabled" => "device_flow_disabled",
                    _ => "Sign in again",
                };
                bail!("GitHub OAuth · {reason}")
            }
        }
        d.next = now() + d.interval;
        Ok(pending(d))
    }
    .await;
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn retries_truncated_metadata_after_success_headers() -> Result<()> {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        std::thread::spawn(move || {
            for body in ["[", "[]"] {
                let (mut socket, _) = listener.accept().unwrap();
                let mut buf = [0; 2048];
                socket.read_exact(&mut buf[..4]).unwrap();
                let mut headers = buf[..4].to_vec();
                while !headers.ends_with(b"\r\n\r\n") {
                    socket.read_exact(&mut buf[..1]).unwrap();
                    headers.push(buf[0]);
                }
                write!(socket, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{body}").unwrap();
            }
        });
        let req = reqwest::Client::builder().no_proxy().build()?.get(format!("http://{addr}/"));
        let (page, more) = tokio::time::timeout(Duration::from_secs(10), json_page(req, "test")).await??;
        assert_eq!(page, json!([]));
        assert!(!more);
        Ok(())
    }

    #[tokio::test]
    async fn device_login_timeout_cancel_and_redaction() -> Result<()> {
        // These tests never open a browser, issue an OAuth request or store a token.
        assert!(oauth("start".into(), Some("bad/id".into()), None).await.is_err());
        let device = |expires| Device {
            client_id: "test-client".into(),
            code: "private-test-value".into(),
            user_code: "display-value".into(),
            expires,
            interval: 5,
            next: now() + 300,
            grant: None,
        };
        *DEVICE.lock().await = Some(device(now() + 600));
        let status = oauth("poll".into(), None, None).await.unwrap();
        assert_eq!(status["code"], "display-value");
        assert!(!status.to_string().contains("private-test-value"));
        oauth("cancel".into(), None, None).await.unwrap();
        assert!(oauth("status".into(), None, None).await.unwrap().is_null());
        *DEVICE.lock().await = Some(device(now() - 1));
        assert!(oauth("poll".into(), None, None).await.unwrap_err().contains("expired"));
        assert!(DEVICE.lock().await.is_none());
        Ok(())
    }
    #[tokio::test]
    async fn private_download_pins_identity_while_switching_accounts() -> Result<()> {
        for login in ["north", "south"] {
            vault::write(&account_key(login)?, login, &format!("test-{login}"))?;
        }
        let select = |login: &str| account("select".into(), Some(login.to_owned()));
        let north = select("north").await.unwrap();
        assert_eq!(north["active"], "north");
        assert!(!north.to_string().contains("test-"));
        let c = client()?;
        SESSION.scope(identity()?, async {
            assert_eq!(select("south").await.unwrap()["active"], "south");
            let req = get(&c, "https://api.github.com/repos/a/b/releases/assets/19").await?.build()?;
            assert_eq!(req.headers()["authorization"], "Bearer test-north");
            assert_eq!(req.headers()["accept"], "application/octet-stream");
            let public = get(&c, "https://github.com/a/b/releases/download/v1/a.zip").await?.build()?;
            assert!(!public.headers().contains_key("authorization"));
            Ok::<_, anyhow::Error>(())
        }).await?;
        assert_eq!(token().await?.as_deref(), Some("test-south"));
        assert!(select("unknown").await.is_err());
        assert_eq!(active()?, "south");
        let after = account("remove".into(), Some("south".into())).await.unwrap();
        assert_eq!(after["active"], "");
        assert_eq!(after["users"], json!(["north"]));
        vault::delete("account/north")?;
        Ok(())
    }

    #[test]
    fn public_registration_and_fork_override() -> Result<()> {
        assert_eq!(client_identity(None)?, OAUTH_CLIENT_ID);
        assert_eq!(client_identity(Some("  "))?, OAUTH_CLIENT_ID);
        assert_eq!(client_identity(Some(" fork-app "))?, "fork-app");
        assert!(client_identity(Some("bad/id")).is_err());
        Ok(())
    }
    #[test]
    fn auth_origin_is_exact() {
        assert!(api_origin(
            &Url::parse("https://api.github.com/repos/a/b").unwrap()
        ));
        for bad in [
            "http://api.github.com/",
            "https://api.github.com:444/",
            "https://api.github.com.example.org/",
            "https://api.github.com@github.com/",
            "https://example.com@api.github.com/",
            "https://codeload.github.com/",
        ] {
            assert!(!api_origin(&Url::parse(bad).unwrap()));
        }
        assert!(!valid_login("../active"));
        assert!(!valid_login("abc\0def"));
    }
    #[test]
    fn successful_last_credit_starts_cooldown_and_preserves_reset() {
        let mut q = Quota::default();
        q.observe(60, 0, 200, "core", 100);
        assert_eq!((q.until, q.reason.as_str()), (200, "primary"));
        q.observe(60, 1, 200, "core", 101);
        assert_eq!(q.remaining, 0);
        q.observe(10, 0, 250, "search", 102);
        assert_eq!(q.until, 200);
        q.observe(60, 59, 400, "core", 201);
        assert_eq!((q.until, q.remaining), (0, 59));
        assert!(q.reason.is_empty());
    }
    #[tokio::test]
    async fn manual_preview_never_inherits_an_accounts_sleep_timer() {
        MANUAL_PREVIEW.scope((), async {
            assert_eq!(quota_delay(101, 100).unwrap_err().to_string(), "quota-until:101");
            assert_eq!(quota_delay(3600, 100).unwrap_err().to_string(), "quota-until:3600");
            assert_eq!(quota_delay(100, 100).unwrap(), 0);
        }).await;
        assert_eq!(quota_delay(3600, 100).unwrap(), 3500);
    }
    #[test]
    fn classifies_quota_and_permissions() {
        assert_eq!(classify(403, None, false, "Access denied", 0), None);
        assert_eq!(classify(401, Some(12), true, "", 0), None);
        assert_eq!(classify(403, Some(90), true, "", 0), Some((90, "primary")));
        assert_eq!(
            classify(403, None, false, "secondary rate limit exceeded", 2),
            Some((240, "secondary"))
        );
        assert_eq!(classify(429, None, false, "", 0), Some((60, "secondary")));
    }
}
