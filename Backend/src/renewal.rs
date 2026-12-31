//! Device grants rotate both credentials at once. Never log, derive Debug for,
//! or return a credential record to the webview. One protected vault value is
//! the commit unit, including the durable reservation before each exchange.
use super::{account_key, now, vault};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{future::Future, time::Duration};

const SIGN_IN: &str = "GitHub authorization expired or revoked. Sign in again.";
const CHANGED: &str = "The saved GitHub account changed during renewal.";
const RETRY: &str = "GitHub renewal temporarily unavailable. Retry later.";
const UNCERTAIN: &str = "Could not confirm GitHub token renewal. Sign in again.";
const TIMEOUT: u64 = 20;
const ATTEMPTS: u8 = 3;
const RESERVATION: u64 = TIMEOUT * ATTEMPTS as u64 + 30;

#[cfg(all(windows, not(test)))]
mod interprocess {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> HANDLE;
        fn WaitForSingleObject(handle: HANDLE, milliseconds: u32) -> u32;
        fn ReleaseMutex(handle: HANDLE) -> i32;
    }

    pub(super) struct Lock(HANDLE);
    impl Lock {
        pub(super) fn acquire(key: &str) -> Result<Self> {
            let digest = crate::hex_digest(Sha256::digest(key.to_ascii_lowercase().as_bytes()));
            let name: Vec<_> = format!("Global\\GitHubReleaseArchivist.Account.{digest}")
                .encode_utf16()
                .chain(Some(0))
                .collect();
            // SAFETY: the name is terminated and valid for the call. Only successful
            // waits acquire ownership. An abandoned mutex is safe because each vault
            // mutation is one replacement and an interrupted exchange is marked.
            unsafe {
                let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
                ensure!(!h.is_null(), "Cannot lock the GitHub account");
                match WaitForSingleObject(h, 3000) {
                    0 | 0x80 => Ok(Self(h)),
                    _ => {
                        CloseHandle(h);
                        bail!("The GitHub account is busy. Retry shortly.")
                    }
                }
            }
        }
    }
    impl Drop for Lock {
        fn drop(&mut self) {
            // SAFETY: each lock stays on the acquiring thread inside transaction().
            unsafe {
                ReleaseMutex(self.0);
                CloseHandle(self.0);
            }
        }
    }
}

fn transaction<T>(login: &str, f: impl FnOnce(&str) -> Result<T>) -> Result<T> {
    let key = account_key(login)?;
    #[cfg(all(windows, not(test)))]
    let _guard = interprocess::Lock::acquire(&key)?;
    // Tests use a thread-local vault. No network, async yield or sleep inside here.
    f(&key)
}

#[derive(Default, Serialize, Deserialize)]
struct Record {
    client: String,
    access: String,
    refresh: String,
    expires: u64,
    refresh_expires: u64,
    renew_at: u64,
    retry_at: u64,
    failures: u8,
    reservation: String,
    pending_until: u64,
}

fn valid_secret(s: &str) -> bool {
    (1..=2560).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_graphic())
}

impl Record {
    fn new(client: &str, data: &Value, at: u64) -> Result<Self> {
        let access = data["access_token"]
            .as_str()
            .filter(|v| valid_secret(v))
            .context("Invalid GitHub access token")?;
        ensure!(
            client.is_empty()
                || ((6..=100).contains(&client.len())
                    && client
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))),
            "Invalid client ID"
        );
        let mut r = Self {
            client: client.into(),
            access: access.into(),
            ..Self::default()
        };
        if ["expires_in", "refresh_token", "refresh_token_expires_in"]
            .iter()
            .any(|&k| data.get(k).is_some())
        {
            let lifetime = data["expires_in"]
                .as_u64()
                .filter(|v| *v > 0)
                .context(SIGN_IN)?;
            let refresh_lifetime = data["refresh_token_expires_in"]
                .as_u64()
                .filter(|v| *v > 0)
                .context(SIGN_IN)?;
            let refresh = data["refresh_token"]
                .as_str()
                .filter(|v| valid_secret(v))
                .context(SIGN_IN)?;
            ensure!(
                !client.is_empty() && refresh != access,
                "Invalid token pair"
            );
            r.refresh = refresh.into();
            r.expires = at.checked_add(lifetime).context(SIGN_IN)?;
            r.refresh_expires = at.checked_add(refresh_lifetime).context(SIGN_IN)?;
            let earliest = r.expires.min(r.refresh_expires);
            // Never continuously refresh grants whose entire lifetime is under five minutes.
            let lead = ((earliest - at) / 10).min(300);
            r.renew_at = earliest - lead;
        }
        Ok(r)
    }

    fn read(key: &str) -> Result<Self> {
        let raw = vault::read(key)?.context("Selected account is missing. Sign in again.")?;
        if raw.starts_with('{') {
            // Do not expose malformed credential content through a deserializer error.
            serde_json::from_str(&raw).map_err(|_| anyhow::anyhow!(SIGN_IN))
        } else {
            ensure!(valid_secret(&raw), "Invalid saved credential");
            Ok(Self {
                access: raw,
                ..Self::default()
            })
        }
    }

    fn write(&self, key: &str, login: &str) -> Result<()> {
        let text = serde_json::to_string(self)
            .map_err(|_| anyhow::anyhow!("Credential encoding failed"))?;
        vault::write(key, login, &text)
    }

    // Keep only display metadata after revocation or while a one-use pair is in flight.
    fn redacted(&self) -> Self {
        Self {
            client: self.client.clone(),
            expires: self.expires,
            refresh_expires: self.refresh_expires,
            ..Self::default()
        }
    }

    fn pending(&self, at: u64) -> bool {
        !self.reservation.is_empty() && self.pending_until > at
    }

    fn revoked(&self, at: u64) -> bool {
        self.refresh_expires != 0 && self.refresh_expires <= at
            || (self.access.is_empty() && !self.pending(at))
    }

    fn usable(&self, at: u64) -> bool {
        valid_secret(&self.access) && !self.revoked(at) && (self.expires == 0 || self.expires > at)
    }
}

pub(super) fn save(login: &str, client_id: &str, response: &Value) -> Result<()> {
    let r = Record::new(client_id, response, now())?;
    transaction(login, |key| r.write(key, login))
}

pub(super) fn remove(login: &str) -> Result<()> {
    transaction(login, vault::delete)
}

pub(super) fn invalidate(login: &str, rejected: &str) -> Result<()> {
    if rejected.is_empty() {
        return Ok(());
    }
    transaction(login, |key| {
        if vault::read(key)?.is_none() {
            return Ok(());
        }
        let r = Record::read(key)?;
        // A delayed 401 for the former token must not sign out a newer grant.
        if r.access == rejected {
            r.redacted().write(key, login)?;
        }
        Ok(())
    })
}

pub(super) fn token(login: &str) -> Result<String> {
    let r = Record::read(&account_key(login)?)?;
    let at = now();
    ensure!(
        !r.pending(at),
        "GitHub renewal is in progress. Retry shortly."
    );
    ensure!(!r.revoked(at), SIGN_IN);
    ensure!(r.usable(at), RETRY);
    Ok(r.access)
}

pub(super) fn status(login: &str) -> Result<Value> {
    let r = Record::read(&account_key(login)?)?;
    let at = now();
    Ok(json!({
        "kind": if r.client.is_empty() {"pat"} else {"oauth"},
        "expiring":r.expires!=0, "expiresAt":r.expires,
        "refreshExpiresAt":r.refresh_expires, "needsLogin":r.revoked(at),
        "refreshing": r.pending(at), "retryAt":r.retry_at,
    }))
}

enum Reply {
    Granted(Value),
    // Only explicit pre-exchange failures allow another attempt with this pair.
    Retry(u64),
    Rejected,
    Unknown,
}

fn classify(code: u16, data: Value, delay: u64) -> Reply {
    if data.get("access_token").is_some() || data.get("refresh_token").is_some() {
        return if code == 200 && data.get("error").is_none() {
            Reply::Granted(data)
        } else {
            Reply::Unknown
        };
    }
    match data["error"].as_str().unwrap_or_default() {
        "bad_refresh_token"
        | "expired_token"
        | "invalid_grant"
        | "invalid_token"
        | "access_denied"
        | "incorrect_client_credentials"
        | "authorization_revoked" => Reply::Rejected,
        "temporarily_unavailable" | "slow_down" => {
            Reply::Retry(delay.max(data["interval"].as_u64().unwrap_or(0)))
        }
        _ if code == 429 => Reply::Retry(delay.max(60)),
        _ if code == 401 => Reply::Rejected,
        _ => Reply::Unknown,
    }
}

async fn post(client_id: String, refresh: String) -> Reply {
    // No redirect, implicit HTTP retry, client secret, query string or scope.
    // Failure after transmitting the request is ambiguous, even on a 5xx.
    let Ok(c) = reqwest::Client::builder()
        .user_agent(concat!(
            "GitHub-Release-Archivist/",
            env!("CARGO_PKG_VERSION")
        ))
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_secs(TIMEOUT))
        .build()
    else {
        return Reply::Retry(0);
    };
    let result = c
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .form(&[
            ("client_id", client_id.as_str()),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
        ])
        .send()
        .await;
    let mut response = match result {
        Ok(r) => r,
        Err(e) if e.is_connect() => return Reply::Retry(0),
        Err(_) => return Reply::Unknown,
    };
    let code = response.status().as_u16();
    let delay = response
        .headers()
        .get("retry-after")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let mut data = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(bytes)) if data.len() + bytes.len() <= 16 * 1024 => {
                data.extend_from_slice(&bytes)
            }
            Ok(None) => break,
            _ => return Reply::Unknown,
        }
    }
    classify(
        code,
        serde_json::from_slice(&data).unwrap_or(Value::Null),
        delay,
    )
}

enum Action {
    Skip,
    Wait,
    Send(Record, String),
}

fn begin(login: &str, force: bool) -> Result<Action> {
    transaction(login, |key| {
        let at = now();
        let r = Record::read(key)?;
        if r.pending(at) {
            return Ok(Action::Wait);
        }
        if r.revoked(at) {
            if !r.access.is_empty() || !r.refresh.is_empty() || !r.reservation.is_empty() {
                r.redacted().write(key, login)?;
            }
            bail!(SIGN_IN)
        }
        if r.expires == 0 || (!force && at < r.renew_at) {
            return Ok(Action::Skip);
        }
        if r.retry_at > at {
            ensure!(!force && r.usable(at), RETRY);
            return Ok(Action::Skip);
        }
        ensure!(valid_secret(&r.refresh) && !r.client.is_empty(), SIGN_IN);
        // Commit a token-free marker BEFORE sending. A crash, cancellation or
        // unreadable response cannot resurrect a possibly spent refresh token.
        let mut marker = r.redacted();
        marker.reservation = uuid::Uuid::new_v4().to_string();
        marker.pending_until = at.saturating_add(RESERVATION);
        marker.write(key, login)?;
        Ok(Action::Send(r, marker.reservation))
    })
}

fn owns(key: &str, reservation: &str) -> Result<()> {
    let current = Record::read(key)?;
    ensure!(
        current.reservation == reservation && current.pending(now()),
        CHANGED
    );
    Ok(())
}

fn commit(login: &str, reservation: &str, next: &Record) -> Result<()> {
    transaction(login, |key| {
        owns(key, reservation)?;
        next.write(key, login)
    })
}

async fn wait_for_peer(login: &str) -> Result<bool> {
    let key = account_key(login)?;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(RESERVATION);
    loop {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let current = Record::read(&key)?;
        if !current.pending(now()) {
            ensure!(!current.revoked(now()), SIGN_IN);
            ensure!(current.usable(now()), RETRY);
            return Ok(current.retry_at == 0);
        }
        ensure!(tokio::time::Instant::now() < deadline, RETRY);
    }
}

async fn renew<F, Fut>(login: &str, force: bool, mut send: F) -> Result<bool>
where
    F: FnMut(String, String) -> Fut,
    Fut: Future<Output = Reply>,
{
    let (mut old, reservation) = match begin(login, force)? {
        Action::Skip => return Ok(false),
        Action::Wait => return wait_for_peer(login).await,
        Action::Send(old, id) => (old, id),
    };
    let key = account_key(login)?;
    for attempt in 0..ATTEMPTS {
        owns(&key, &reservation)?;
        let issued = now();
        let reply = if old.refresh_expires <= issued {
            Reply::Rejected
        } else {
            send(old.client.clone(), old.refresh.clone()).await
        };
        match reply {
            Reply::Granted(data) => {
                let next = Record::new(&old.client, &data, issued).ok().filter(|new| {
                    !new.refresh.is_empty()
                        && new.refresh != old.refresh
                        && new.access != old.access
                });
                if let Some(next) = next {
                    // A vault failure after rotation permits local writes only.
                    // Recheck ownership each time so logout and re-login always win.
                    for write_attempt in 0..3 {
                        if commit(login, &reservation, &next).is_ok() {
                            return Ok(true);
                        }
                        owns(&key, &reservation)?;
                        if write_attempt < 2 {
                            tokio::time::sleep(Duration::from_millis(100 << write_attempt)).await;
                        }
                    }
                    bail!("Could not persist the renewed credentials. Sign in again.")
                }
                commit(login, &reservation, &old.redacted())?;
                bail!(UNCERTAIN)
            }
            Reply::Retry(delay) => {
                let pause = delay.max(1 << attempt);
                if attempt + 1 < ATTEMPTS && pause <= 5 {
                    tokio::time::sleep(Duration::from_secs(pause)).await;
                    continue;
                }
                old.failures = old.failures.saturating_add(1);
                let backoff = 30u64 << (old.failures - 1).min(6);
                old.retry_at = now().saturating_add(backoff.max(delay.min(86_400)));
                commit(login, &reservation, &old)?;
                // A failed pre-emptive renewal must not block a still-valid grant.
                ensure!(!force && old.usable(now()), RETRY);
                return Ok(false);
            }
            Reply::Rejected => {
                commit(login, &reservation, &old.redacted())?;
                bail!(SIGN_IN)
            }
            Reply::Unknown => {
                commit(login, &reservation, &old.redacted())?;
                bail!(UNCERTAIN)
            }
        }
    }
    bail!(RETRY)
}

pub(super) async fn refresh(login: &str, force: bool) -> Result<bool> {
    renew(login, force, post).await
}

pub(super) fn start() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| {
        tauri::async_runtime::spawn(async {
            loop {
                if let Ok(users) = vault::list() {
                    for login in users {
                        let Ok(key) = account_key(&login) else {
                            continue;
                        };
                        let Ok(r) = Record::read(&key) else { continue };
                        let at = now();
                        if r.expires != 0
                            && !r.access.is_empty()
                            && at >= r.renew_at
                            && at >= r.retry_at
                        {
                            tauri::async_runtime::spawn(async move {
                                let _ = refresh(&login, false).await;
                            });
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, future::ready};

    const USER: &str = "renew-test";
    const CLIENT: &str = "test-client";
    fn pair(version: &str) -> Value {
        json!({"access_token":format!("mock-access-{version}"),"expires_in":28800,
            "refresh_token":format!("mock-refresh-{version}"),"refresh_token_expires_in":15897600})
    }
    fn initial() -> Result<()> {
        save(USER, CLIENT, &pair("one"))
    }
    fn saved() -> Result<Record> {
        Record::read(&account_key(USER)?)
    }

    #[test]
    fn login_metadata_is_redacted_and_short_grants_have_proportional_lead() -> Result<()> {
        let standard = Record::new(CLIENT, &pair("long"), 1000)?;
        assert_eq!(standard.renew_at, 1000 + 28800 - 300);
        let mut short = pair("short");
        short["expires_in"] = json!(40);
        let brief = Record::new(CLIENT, &short, 1000)?;
        assert_eq!((brief.renew_at, brief.expires), (1036, 1040));
        save(USER, CLIENT, &short)?;
        let metadata = status(USER)?;
        assert_eq!(metadata["kind"], "oauth");
        assert_eq!(metadata["expiring"], true);
        assert!(!metadata.to_string().contains("mock-"));
        assert!(!metadata.to_string().contains(CLIENT));
        short["refresh_token_expires_in"] = Value::Null;
        assert!(save(USER, CLIENT, &short).is_err());
        assert_eq!(token(USER)?, "mock-access-short");
        Ok(())
    }

    #[tokio::test]
    async fn legacy_personal_and_static_oauth_credentials_are_never_refreshed() -> Result<()> {
        vault::write(&account_key(USER)?, USER, "legacy-token")?;
        assert_eq!(token(USER)?, "legacy-token");
        assert_eq!(status(USER)?["kind"], "pat");
        assert!(!refresh(USER, true).await?);
        save(USER, CLIENT, &json!({"access_token":"static-token"}))?;
        assert_eq!(status(USER)?["kind"], "oauth");
        assert!(!refresh(USER, true).await?);
        assert_eq!(token(USER)?, "static-token");
        save(USER, "", &json!({"access_token":"personal-token"}))?;
        assert_eq!(status(USER)?["kind"], "pat");
        assert_eq!(token(USER)?, "personal-token");
        Ok(())
    }

    #[tokio::test]
    async fn simultaneous_renewals_exchange_once_and_delayed_401_cannot_revoke_new_pair(
    ) -> Result<()> {
        initial()?;
        let calls = Cell::new(0);
        let send = |client: String, refresh: String| {
            assert_eq!(client, CLIENT);
            assert_eq!(refresh, "mock-refresh-one");
            calls.set(calls.get() + 1);
            assert_eq!(status(USER).unwrap()["refreshing"], true);
            assert!(token(USER).is_err());
            async {
                tokio::task::yield_now().await;
                Reply::Granted(pair("two"))
            }
        };
        let (first, second) = tokio::join!(renew(USER, true, send), renew(USER, true, send));
        assert!(first? && second?);
        assert_eq!(calls.get(), 1);
        assert_eq!(saved()?.refresh, "mock-refresh-two");
        assert_eq!(token(USER)?, "mock-access-two");
        assert!(!renew(USER, false, send).await?);
        invalidate(USER, "mock-access-one")?;
        assert_eq!(token(USER)?, "mock-access-two");
        invalidate(USER, "mock-access-two")?;
        assert!(token(USER).is_err());
        assert!(saved()?.refresh.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn in_flight_reply_cannot_restore_removed_or_replaced_login() -> Result<()> {
        initial()?;
        assert!(renew(USER, true, |_, _| {
            remove(USER).unwrap();
            ready(Reply::Granted(pair("two")))
        })
        .await
        .is_err());
        assert!(vault::read(&account_key(USER)?)?.is_none());
        initial()?;
        assert!(renew(USER, true, |_, _| {
            save(USER, CLIENT, &pair("independent")).unwrap();
            ready(Reply::Granted(pair("two")))
        })
        .await
        .is_err());
        assert_eq!(token(USER)?, "mock-access-independent");
        Ok(())
    }

    #[test]
    fn interrupted_exchange_leaves_no_reusable_pair_even_after_restart() -> Result<()> {
        initial()?;
        assert!(matches!(begin(USER, true)?, Action::Send(..)));
        let mut marker = saved()?;
        assert!(marker.access.is_empty() && marker.refresh.is_empty());
        assert!(matches!(begin(USER, true)?, Action::Wait));
        marker.pending_until = now().saturating_sub(1);
        marker.write(&account_key(USER)?, USER)?;
        assert!(begin(USER, true).is_err());
        assert_eq!(status(USER)?["needsLogin"], true);
        assert!(token(USER).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn unknown_outcome_reused_pair_or_bad_refresh_require_new_authorization() -> Result<()> {
        for outcome in [
            classify(500, json!({"message":"mock-secret-in-error"}), 0),
            classify(200, json!({"error":"bad_refresh_token"}), 0),
            classify(200, json!({"access_token":"mock-incomplete"}), 0),
            Reply::Granted(pair("one")),
        ] {
            initial()?;
            let mut reply = Some(outcome);
            let err = renew(USER, true, |_, _| {
                ready(reply.take().expect("must not replay"))
            })
            .await
            .unwrap_err();
            assert!(!err.to_string().contains("mock-"));
            assert_eq!(status(USER)?["needsLogin"], true);
            assert!(saved()?.refresh.is_empty());
            assert!(token(USER).is_err());
            assert!(begin(USER, true).is_err());
        }
        Ok(())
    }

    #[tokio::test]
    async fn expired_access_can_renew_but_expired_refresh_is_erased_without_a_request() -> Result<()>
    {
        initial()?;
        let mut old = saved()?;
        old.expires = now() - 1;
        old.renew_at = old.expires - 1;
        old.write(&account_key(USER)?, USER)?;
        assert!(token(USER).is_err());
        assert!(renew(USER, false, |_, _| ready(Reply::Granted(pair("new")))).await?);
        assert_eq!(token(USER)?, "mock-access-new");
        old.refresh_expires = now() - 1;
        old.write(&account_key(USER)?, USER)?;
        assert!(begin(USER, false).is_err());
        assert_eq!(status(USER)?["needsLogin"], true);
        assert!(saved()?.refresh.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn temporary_pre_exchange_error_honors_retry_after_and_preserves_valid_access(
    ) -> Result<()> {
        initial()?;
        assert!(
            renew(USER, true, |_, _| ready(classify(429, Value::Null, 120)))
                .await
                .is_err()
        );
        assert_eq!(token(USER)?, "mock-access-one");
        assert!(saved()?.retry_at > now() + 110);
        assert!(begin(USER, true).is_err());
        assert!(matches!(begin(USER, false)?, Action::Skip));
        let mut old = saved()?;
        old.retry_at = 0;
        old.write(&account_key(USER)?, USER)?;
        let attempts = Cell::new(0);
        assert!(
            renew(USER, true, |_, _| {
                attempts.set(attempts.get() + 1);
                ready(if attempts.get() == 1 {
                    classify(503, json!({"error":"temporarily_unavailable"}), 0)
                } else {
                    Reply::Granted(pair("two"))
                })
            })
            .await?
        );
        assert_eq!(attempts.get(), 2);
        assert_eq!(saved()?.retry_at, 0);
        assert_eq!(token(USER)?, "mock-access-two");
        Ok(())
    }
}
