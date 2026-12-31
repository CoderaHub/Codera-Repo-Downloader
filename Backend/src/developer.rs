//! Optional GitHub CLI commands, with a narrow allowlist and a one-use
//! approval bound to the authenticated user, target and complete write body.
use super::*;
use std::{process::Stdio, sync::Mutex, time::Instant};
use tokio::io::AsyncWriteExt;

struct Request {
    method: &'static str,
    path: String,
    body: Option<Value>,
    filter: Option<&'static str>,
}

fn field(data: &Value, name: &str, max: usize) -> Result<String> {
    let val = data[name].as_str().unwrap_or_default().trim();
    ensure!(
        !val.is_empty() && val.len() <= max && !val.contains('\0'),
        "Invalid {name}"
    );
    Ok(val.into())
}
fn branch(data: &Value, name: &str) -> Result<String> {
    let v = field(data, name, 240)?;
    ensure!(
        !v.contains("..")
            && v.split('/').all(|item| !item.is_empty()
                && !item.starts_with(['.', '-'])
                && !item.ends_with('.')
                && !item.ends_with(".lock"))
            && v.chars().all(|c| c.is_alphanumeric() || "_-./".contains(c)),
        "Invalid branch"
    );
    Ok(v)
}
fn plan(repo: &str, operation: &str, data: &Value) -> Result<Request> {
    if operation == "extensions" {
        return Ok(Request {
            method: "LIST",
            path: String::new(),
            body: None,
            filter: None,
        });
    }
    let repo = super::repository(repo)?;
    ensure!(
        repo.is_ascii() && !repo.starts_with('-'),
        "Invalid repository"
    );
    let base = format!("repos/{repo}");
    let page = data["page"].as_u64().unwrap_or(1);
    ensure!((1..=10000).contains(&page), "Invalid page");
    let number = || -> Result<u64> {
        data["number"]
            .as_u64()
            .filter(|n| *n > 0)
            .context("Positive number required")
    };
    let state = || -> Result<&str> {
        match data["state"].as_str() {
            Some("open") => Ok("open"),
            Some("closed") => Ok("closed"),
            _ => bail!("Invalid state"),
        }
    };
    let query = format!("per_page=20&page={page}");
    let mut filter = None;
    let (method, path, body) = match operation {
        "api" => {
            let path = match data["endpoint"].as_str() {
                Some("metadata") | None => base,
                Some("languages") => format!("{base}/languages"),
                Some("contributors") => format!("{base}/contributors?{query}"),
                Some("tags") => format!("{base}/tags?{query}"),
                Some("commits") => format!("{base}/commits?{query}"),
                Some("releases") => format!("{base}/releases?{query}"),
                Some("workflows") => format!("{base}/actions/workflows?{query}"),
                _ => bail!("Unsupported read endpoint"),
            };
            ("GET", path, None)
        }
        "branches" => {
            filter = Some("[.[] | {name, sha: .commit.sha, protected}]");
            ("GET", format!("{base}/branches?{query}"), None)
        }
        "issues" => {
            filter=Some("[.[] | select(.pull_request == null) | {number, title, state, user: .user.login, url: .html_url}]");
            ("GET", format!("{base}/issues?state=all&{query}"), None)
        }
        "pulls" => {
            filter=Some("[.[] | {number, title, state, user: .user.login, head: .head.ref, base: .base.ref, url: .html_url}]");
            ("GET", format!("{base}/pulls?state=all&{query}"), None)
        }
        "runs" => {
            filter = Some(
                "[.workflow_runs[] | {id, name, status, conclusion, head_branch, url: .html_url}]",
            );
            ("GET", format!("{base}/actions/runs?{query}"), None)
        }
        "createBranch" => {
            let sha = field(data, "sha", 40)?;
            ensure!(
                sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
                "Expected a 40-character commit SHA"
            );
            let name = branch(data, "branch")?;
            (
                "POST",
                format!("{base}/git/refs"),
                Some(json!({"ref":format!("refs/heads/{name}"),"sha":sha})),
            )
        }
        "createIssue" | "createPull" => {
            let title = field(data, "title", 256)?;
            let body = s(data, "body");
            ensure!(
                body.len() <= 32000 && !body.contains('\0'),
                "Invalid description"
            );
            if operation == "createIssue" {
                (
                    "POST",
                    format!("{base}/issues"),
                    Some(json!({"title":title,"body":body})),
                )
            } else {
                let head = branch(data, "head")?;
                let target = branch(data, "base")?;
                ensure!(head != target, "Choose different branches");
                (
                    "POST",
                    format!("{base}/pulls"),
                    Some(json!({"title":title,"body":body,"head":head,"base":target})),
                )
            }
        }
        "issueState" | "pullState" => {
            let target = if operation == "issueState" {
                "issues"
            } else {
                "pulls"
            };
            (
                "PATCH",
                format!("{base}/{target}/{}", number()?),
                Some(json!({"state":state()?})),
            )
        }
        "rerun" | "cancel" => (
            "POST",
            format!("{base}/actions/runs/{}/{operation}", number()?),
            None,
        ),
        _ => bail!("Unsupported GitHub action"),
    };
    Ok(Request {
        method,
        path,
        body,
        filter,
    })
}

fn executable() -> Result<PathBuf> {
    for var in ["ProgramW6432", "ProgramFiles", "LOCALAPPDATA"] {
        if let Some(root) = std::env::var_os(var) {
            let mut folder = PathBuf::from(root);
            if var == "LOCALAPPDATA" {
                folder.push("Programs")
            }
            let path = folder.join("GitHub CLI").join("gh.exe");
            if path.is_absolute() && path.is_file() {
                return Ok(path);
            }
        }
    }
    bail!("Install GitHub CLI for Windows in its standard location to use these optional tools.")
}
async fn run(req: &Request, secret: Option<&str>) -> Result<String> {
    let exe = executable()?;
    let mut cmd = tokio::process::Command::new(&exe);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    cmd.current_dir(exe.parent().context("Missing GitHub CLI folder")?)
        .kill_on_drop(true)
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_HOST", "github.com")
        .env("NO_COLOR", "1")
        .env_remove("GH_DEBUG")
        .env_remove("GH_REPO")
        .env_remove("GH_FORCE_TTY")
        .env_remove("GITHUB_TOKEN")
        .env_remove("GH_TRACE")
        .env("GH_PAGER", "")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(secret) = secret {
        cmd.env("GH_TOKEN", secret);
    }
    if req.method == "LIST" {
        cmd.args(["extension", "list"]);
    } else {
        cmd.args([
            "api",
            "--hostname",
            "github.com",
            "--method",
            req.method,
            &req.path,
        ]);
        if let Some(filter) = req.filter {
            cmd.args(["--jq", filter]);
        }
        if req.body.is_some() {
            cmd.args(["--input", "-"]);
        }
        if req.method != "GET" {
            cmd.arg("--silent");
        }
    }
    cmd.stdin(if req.body.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    let output = tokio::time::timeout(Duration::from_secs(45), async {
        let mut child = cmd.spawn()?;
        if let Some(body) = &req.body {
            let mut input = child
                .stdin
                .take()
                .context("Could not open GitHub CLI input")?;
            input.write_all(&serde_json::to_vec(body)?).await?;
            input.shutdown().await?;
        }
        Ok::<_, anyhow::Error>(child.wait_with_output().await?)
    })
    .await
    .context("GitHub CLI timed out. Check the remote state before retrying a write.")??;
    // CLI stderr can include URLs and diagnostic information. Do not forward it.
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if output.status.code() == Some(4) || stderr.contains("gh auth login") {
            bail!("Sign in to GitHub first.")
        }
        for code in [401, 403, 404, 409, 422, 429, 500, 502, 503] {
            if stderr.contains(&format!("HTTP {code}")) {
                bail!("GitHub CLI · HTTP {code}")
            }
        }
        bail!("GitHub CLI failed. Check the account, permissions, and repository.")
    }
    ensure!(
        output.stdout.len() <= 2 * 1024 * 1024,
        "Response too large. Choose a smaller view."
    );
    let mut text = String::from_utf8(output.stdout)?;
    if let Some(token) = secret.filter(|s| !s.is_empty()) {
        text = text.replace(token, "[redacted]")
    }
    let mask = regex::Regex::new(r"(?:github_pat_|gh[pousr]_)[A-Za-z0-9_]{15,}")?;
    Ok(mask.replace_all(&text, "[redacted]").into_owned())
}

struct Approval {
    key: String,
    digest: String,
    issued: Instant,
}
static PENDING: Mutex<Option<Approval>> = Mutex::new(None);
fn approval(req: &Request, login: &str, confirm: Option<&str>) -> Result<Option<Value>> {
    let preview = json!({"login":login,"method":req.method,"target":req.path,"payload":req.body});
    let digest = crate::hex_digest(Sha256::digest(serde_json::to_vec(&preview)?));
    let mut slot = PENDING.lock().unwrap();
    if let Some(key) = confirm {
        let pending = slot.take().context("Review the request again")?;
        ensure!(
            pending.key == key
                && pending.digest == digest
                && pending.issued.elapsed() < Duration::from_secs(120),
            "Request changed or expired. Review again."
        );
        Ok(None)
    } else {
        let key = uuid::Uuid::new_v4().to_string();
        let result = json!({"review":preview,"key":key});
        *slot = Some(Approval {
            key,
            digest,
            issued: Instant::now(),
        });
        Ok(Some(result))
    }
}
#[tauri::command]
pub async fn github(
    repo: String,
    operation: String,
    data: Value,
    confirm: Option<String>,
) -> Result<Value, String> {
    let result: Result<Value> = async {
        let req = plan(&repo, &operation, &data)?;
        let secret = accounts::token().await?;
        if req.method == "GET" || req.method == "LIST" {
            let text = run(&req, secret.as_deref()).await?;
            let command = if req.method == "LIST" {
                "gh extension list".into()
            } else {
                let filter = req
                    .filter
                    .map(|f| format!(" --jq '{f}'"))
                    .unwrap_or_default();
                format!(
                    "gh api --hostname github.com --method GET '{}'{}",
                    req.path, filter
                )
            };
            let rows = serde_json::from_str::<Value>(&text).unwrap_or_else(|_| Value::String(text));
            return Ok(json!({"result":rows,"command":command}));
        }
        // GET /user does not mutate remote state. Verify login on both review and submit.
        let identity = Request {
            method: "GET",
            path: "user".to_string(),
            body: None,
            filter: Some(".login"),
        };
        let login = run(&identity, secret.as_deref()).await?;
        ensure!(!login.trim().is_empty(), "Sign in to GitHub first");
        if let Some(review) = approval(&req, login.trim(), confirm.as_deref())? {
            return Ok(review);
        }
        run(&req, secret.as_deref()).await?;
        Ok(json!({"done":true}))
    }
    .await;
    result.map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn narrow_commands() {
        for (repo, op, data) in [
            ("a/b", "api", json!({"endpoint":"../../user"})),
            ("a/b", "run", json!({})),
            ("--/b", "branches", json!({})),
            (
                "a/b",
                "createBranch",
                json!({"branch":"../foo","sha":"0".repeat(40)}),
            ),
            ("a/b", "cancel", json!({"number":"--help"})),
        ] {
            assert!(plan(repo, op, &data).is_err())
        }
        let req = plan("a/b", "issues", &json!({"page":3})).unwrap();
        assert_eq!(req.path, "repos/a/b/issues?state=all&per_page=20&page=3");
        assert_eq!(req.method, "GET");
    }
    #[test]
    fn writes_require_exact_single_use_confirmation() {
        let req = plan("a/b", "issueState", &json!({"number":9,"state":"open"})).unwrap();
        let changed = plan("a/b", "issueState", &json!({"number":9,"state":"closed"})).unwrap();
        let start = || {
            approval(&req, "name", None).unwrap().unwrap()["key"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        assert!(approval(&req, "other", Some(&start())).is_err());
        assert!(approval(&changed, "name", Some(&start())).is_err());
        let key = start();
        assert!(approval(&req, "name", Some(&key)).unwrap().is_none());
        assert!(approval(&req, "name", Some(&key)).is_err());
    }
}
