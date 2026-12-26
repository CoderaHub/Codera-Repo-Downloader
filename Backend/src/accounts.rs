//! GitHub sign-in and quota handling. Only account names and the short-lived
//! human verification code are sent back to WebView2.
use super::*;
use reqwest::{RequestBuilder, Response};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(windows)]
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
            Ok(Some(
                std::str::from_utf8(std::slice::from_raw_parts(c.blob, c.size as usize))?
                    .to_owned(),
            ))
        }
    }
    pub fn write(key: &str, user: &str, value: &str) -> Result<()> {
        ensure!(
            (1..=2560).contains(&value.len()),
            "Invalid credential length"
        );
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

#[cfg(not(windows))]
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
    if cfg!(test) {
        return Ok(String::new());
    }
    Ok(vault::read("active")?.unwrap_or_default())
}
fn env_token() -> Option<String> {
    std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
}
pub(super) fn token() -> Result<Option<String>> {
    let login = active()?;
    if login.is_empty() {
        return Ok(env_token());
    }
    let secret = vault::read(&account_key(&login)?)?
        .context("Selected account is missing. Sign in again.")?;
    Ok(Some(secret))
}
pub(super) fn has_token() -> Result<bool> {
    Ok(token()?.is_some())
}
pub(super) fn git_header() -> Result<Option<String>> {
    // Use reqwest's Basic encoder. Pass the header to Git through process-local
    // environment variables, never command arguments or persisted config.
    let Some(secret) = token()? else {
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
pub(super) fn get(c: &Client, url: &str) -> Result<RequestBuilder> {
    let u = Url::parse(url)?;
    let mut req = c.get(u.clone());
    if api_origin(&u) {
        if let Some(secret) = token()? {
            req = req.bearer_auth(secret)
        }
        if u.path().contains("/releases/assets/") {
            req = req.header("Accept", "application/octet-stream");
        }
    }
    Ok(req)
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
fn update_quota(r: &Response, wait: Option<u64>, reason: &str) {
    if !api_origin(r.url()) {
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
    if let Some(limit) = num("x-ratelimit-limit") {
        q.limit = limit;
        q.remaining = num("x-ratelimit-remaining").unwrap_or_default();
        q.reset = num("x-ratelimit-reset").unwrap_or_default();
        q.resource = header("x-ratelimit-resource").to_string();
        q.observed = now();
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
    (
        format!("{detail} {}", msg.chars().take(350).collect::<String>()),
        None,
    )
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
    let github = req
        .try_clone()
        .context("Invalid API request")?
        .build()
        .map(|r| api_origin(r.url()))?;
    for attempt in 0..5u32 {
        if github {
            let until = QUOTA.lock().unwrap().as_ref().map_or(0, |q| q.until);
            let wait = until.saturating_sub(now()).min(86400);
            if wait > 0 {
                tokio::time::sleep(Duration::from_secs(wait)).await;
            }
        }
        let r = match req.try_clone().context("Invalid API request")?.send().await {
            Ok(r) => r,
            Err(e) if attempt == 4 => return Err(e.without_url().into()),
            Err(_) => {
                tokio::time::sleep(Duration::from_secs(1 << attempt)).await;
                continue;
            }
        };
        if r.status().is_success() {
            update_quota(&r, None, "");
            return Ok(r.json().await.map_err(|e| e.without_url())?);
        }
        let code = r.status().as_u16();
        let delay = super::transfer::rate_delay(&r);
        let (reason, limit) = problem(r, attempt).await;
        let wait = match limit {
            Some(w) => w,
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
        let r = get(&client()?, "https://api.github.com/rate_limit")?
            .send()
            .await?;
        if !r.status().is_success() {
            let code = r.status().as_u16();
            let (reason, wait) = problem(r, 0).await;
            if wait.is_none() {
                bail!("GitHub {code} · {reason}")
            }
        } else {
            update_quota(&r, None, "");
            let data = r.json::<Value>().await?;
            let core = &data["resources"]["core"];
            if let (Some(limit), Some(remaining), Some(reset)) = (
                core["limit"].as_u64(),
                core["remaining"].as_u64(),
                core["reset"].as_u64(),
            ) {
                let mut q = QUOTA.lock().unwrap();
                if q.as_ref().is_none_or(|s| s.observed == 0) {
                    *q = Some(Quota {
                        limit,
                        remaining,
                        reset,
                        until: 0,
                        reason: String::new(),
                        resource: "core".into(),
                        observed: now(),
                    })
                }
            }
        }
        Ok(json!(QUOTA.lock().unwrap().clone().unwrap_or_default()))
    }
    .await;
    result.map_err(|e| e.to_string())
}

fn session_client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("GitHub-Release-Archivist/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}
async fn save(secret: &str) -> Result<String> {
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
    vault::write(&account_key(&user)?, &user, secret)?;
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
                save(value).await?;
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
                let key = account_key(value)?;
                if active()?.eq_ignore_ascii_case(value) {
                    vault::delete("active")?;
                    *QUOTA.lock().unwrap() = None;
                }
                vault::delete(&key)?;
            }
            _ => bail!("Unknown action"),
        }
        Ok(json!({"users":vault::list()?,"active":active()?,"env":env_token().is_some()}))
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
                let id = client_id.unwrap_or_default().trim().to_owned();
                ensure!(
                    (6..=100).contains(&id.len())
                        && id
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c)),
                    "Invalid client ID"
                );
                let scope = if private == Some(true) { "repo" } else { "" };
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
                let user = save(&s(&v, "access_token")).await?;
                *device = None;
                return Ok(json!({"user":user}));
            }
            _ => {
                *device = None;
                bail!("GitHub OAuth · {error}")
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
