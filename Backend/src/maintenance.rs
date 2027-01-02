use super::*;
use std::collections::BTreeMap;

fn escape(v: &str) -> String {
    v.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn verify_row(row: &Value) -> Result<()> {
    if !row["job"]["hub"].is_null() {return hf::verify_row(row)}
    let data = &row["result"];
    let path = PathBuf::from(s(data, "path"));
    ensure!(
        path.is_absolute() && !path.is_symlink(),
        "Invalid archive path"
    );
    if row["manualLink"]==true {
        layout::safe_root(&path)?;
        let mut files=BTreeMap::new();
        repair::walk(&path,&path,true,&mut files,&mut Vec::new())?;
        for (name,digest) in data["hashes"].as_object().context("Missing inventory")?{
            ensure!(files.get(name).map(String::as_str)==digest.as_str(),"Missing or changed: {name}");
        }
        return Ok(())
    }
    if data["flat"] == true {
        flat::check(row)?;
    } else {
        let map = if path.is_dir() {
            inventory(&path)?
        } else {
            audit_zip(&path)?
        };
        ensure!(json!(map) == data["hashes"], "Integrity check failed");
    }
    Ok(())
}
#[tauri::command]
pub async fn audit_library(app: tauri::AppHandle) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let rows = history(app.clone())?;
        let mut failures = BTreeMap::new();
        let mut checked = 0;
        for row in rows.iter().filter(|r| r["state"] == "done" && r["hiddenLibrary"] != true) {
            let id = s(&row["job"], "id");
            let _guard = removal::Guard::acquire(&app, &id).map_err(|e| e.to_string())?;
            if let Err(e) = verify_row(row) {
                failures.insert(id, e.to_string());
            }
            checked += 1;
        }
        Ok(json!({"checked":checked,"failed":failures}))
    })
    .await
    .map_err(|e| e.to_string())?
}
fn page(rows: &[Value]) -> String {
    let mut html = String::from(
        r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'"><title>Archive inventory</title><style>body{margin:5% auto;max-width:960px;padding:1em;background:#101323;color:#e0e3fb;font:16px system-ui}input,details{background:#1a2035;color:inherit;padding:1em;border-radius:12px;border:1px solid #363958;margin:12px auto;overflow-wrap:anywhere}summary{color:#b0a4ff;cursor:pointer;font-weight:600}input{width:96%}small{color:#9ab8d9}</style><h1>Codera Repo Downloader</h1><input type="search" placeholder="Filter releases, paths and fingerprints" aria-label="Search"><main>"#,
    );
    for row in rows {
        let job = &row["job"];
        let res = &row["result"];
        let repo_raw = s(job, "repo");
        let tag_raw = s(&job["r"], "tag");
        let (platform, clean_repo) = format::display_repo(&repo_raw);
        let tag = format::display_tag(&tag_raw);
        let size_text = format::bytes(res["bytes"].as_u64().unwrap_or(0));
        html += &format!(
            "<details><summary>[{}] {} · {} · {}</summary><p>{}</p>",
            escape(platform),
            escape(clean_repo),
            escape(tag),
            escape(&size_text),
            escape(&s(res, "path"))
        );
        if let Some(summary) = row.get("summary") {
            let total = summary["totalMs"].as_u64().map(format::duration_ms).unwrap_or_else(|| "—".into());
            let active = summary["transferMs"].as_u64().map(format::duration_ms).unwrap_or_else(|| "—".into());
            let avg = if summary["importedOnly"] == true {
                "Local import / reused".into()
            } else {
                summary["avgSpeedBps"].as_u64().map(format::rate).unwrap_or_else(|| "—".into())
            };
            html += &format!(
                "<p><small>Started (Unix): {} · Finished (Unix): {} · Total: {} · Active transfer: {} · Average speed: {}</small></p>",
                summary["startedAt"].as_u64().unwrap_or(0),
                summary["finishedAt"].as_u64().unwrap_or(0),
                escape(&total),
                escape(&active),
                escape(&avg),
            );
        }
        if let Some(map) = res["hashes"].as_object() {
            for (k, v) in map {
                html += &format!(
                    "<p>{}<br><small>{}</small></p>",
                    escape(k),
                    escape(v.as_str().unwrap_or(""))
                );
            }
        }
        html += "</details>";
    }
    html+="</main><script>document.querySelector('input').oninput=e=>{for(const d of document.querySelectorAll('details'))d.hidden=!d.textContent.toLowerCase().includes(e.target.value.toLowerCase())}</script></html>";
    html
}
#[tauri::command]
pub async fn report(app: tauri::AppHandle, dir: String, repo: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<String> {
        let rows: Vec<_> = history(app)
            .map_err(anyhow::Error::msg)?
            .into_iter()
            .filter(|r| r["state"] == "done" && r["hiddenLibrary"] != true)
            .filter(|r| repo.as_ref().is_none_or(|p| r["job"]["repo"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(p))))
            .map(|mut r| {
                if let Some(fields) = r.as_object_mut() {
                    for field in ["hiddenHistory", "historyBatch", "hiddenLibrary", "libraryBatch"] {
                        fields.remove(field);
                    }
                }
                r
            })
            .collect();
        ensure!(!rows.is_empty(), "No matching archives");
        let folder = new_dir(Path::new(&dir), "Archive inventory")?;
        put(folder.join("index.html"), &page(&rows))?;
        put(
            folder.join("Manifest.json"),
            &serde_json::to_string_pretty(&json!({"schema":1,"releases":rows}))?,
        )?;
        Ok(folder.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

// Store queue snapshots independently of the browser's small localStorage quota.
#[tauri::command]
pub async fn recover_queue(app: tauri::AppHandle, body: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<String> {
        let db = database(&app)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS pending(id INTEGER PRIMARY KEY, body TEXT NOT NULL)",
        )?;
        if let Some(b) = body {
            db.execute("INSERT OR REPLACE INTO pending VALUES(1,?1)", [b])?;
            return Ok(String::new());
        }
        use rusqlite::OptionalExtension;
        Ok(db
            .query_row("SELECT body FROM pending WHERE id=1", [], |row| row.get(0))
            .optional()?
            .unwrap_or_default())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[test]
fn report_escapes_release_text() {
    let html = page(&[json!({"job":{"repo":"a/b","r":{"tag":"</summary><img>"}}})]);
    assert!(!html.contains("<img>") && html.contains("&lt;img&gt;"));
}
