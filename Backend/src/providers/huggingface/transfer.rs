use super::storage::*;
use super::*;
use std::sync::Arc;

pub(crate) fn client_hf_pub() -> Result<Client> {
    client_hf()
}
pub(crate) fn token_pub(app: &tauri::AppHandle, account: &str) -> Result<String> {
    token(app, account)
}
pub(crate) async fn api_pub(c: &Client, path: &str, key: &str) -> Result<Value> {
    api(c, path, key).await
}

fn progress(app: &tauri::AppHandle, j: &Job, a: &Asset, state: &str, n: u64, rate: u64, wait: u64) {
    crate::fair::progress(&app,json!({"id":j.id,"file":a.name,"state":state,"size":a.size,"done":n,"rate":rate,"wait":wait}));
}
async fn check(path: PathBuf, a: Asset) -> Result<String> {
    tokio::task::spawn_blocking(move || checked(&path, &a)).await?
}
async fn receive(
    c: &Client,
    spec: &Spec,
    a: &Asset,
    key: &str,
    part: &Path,
    app: &tauri::AppHandle,
    j: &Job,
    limit: u64,
    tracker: &Arc<metrics::JobTracker>,
) -> Result<()> {
    let mut pos = if regular(part, false)? {
        part.metadata()?.len()
    } else {
        0
    };
    if pos == a.size && part.exists() {
        return Ok(());
    }
    if pos >= a.size {
        pos = 0;
    }
    let r = get(c, spec.url(&a.name)?, key, pos);
    tokio::pin!(r);
    let mut r = loop {
        tokio::select! {
            response=&mut r=>break response?,
            _=tokio::time::sleep(Duration::from_millis(150))=>{ready(app,&j.id).await?;}
        }
    };
    match r.status().as_u16() {
        206 => {
            let range = r
                .headers()
                .get("Content-Range")
                .and_then(|h| h.to_str().ok())
                .unwrap_or_default();
            ensure!(
                a.size > pos && range == format!("bytes {pos}-{}/{}", a.size - 1, a.size),
                "Invalid Hub range"
            );
        }
        200 => pos = 0,
        416 if pos > 0 => {
            fs::remove_file(part)?;
            bail!("Restart partial")
        }
        code => {
            let delay = r
                .headers()
                .get("Retry-After")
                .and_then(|h| h.to_str().ok()?.parse::<u64>().ok())
                .unwrap_or(0);
            if matches!(code, 408 | 429 | 500..=599) {
                bail!("Retry {}", delay)
            }
            bail!("Hub HTTP {code}")
        }
    }
    if let Some(n) = r.content_length() {
        ensure!(n == a.size - pos, "Unexpected response size");
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(pos > 0)
        .truncate(pos == 0)
        .open(part)?;
    let (start, base) = (Instant::now(), pos);
    let (mut tick, mut last) = (start, pos);
    let mut tx_guard = Some(tracker.begin_transfer());
    progress(app, j, a, "downloading", pos, 0, 0);
    loop {
        if status(app, &j.id) == "pause" {
            tx_guard.take();
            let _pause = tracker.begin_pause();
            progress(app, j, a, "paused", pos, 0, 0);
            ready(app, &j.id).await?;
            tx_guard = Some(tracker.begin_transfer());
        }
        ready(app, &j.id).await?;
        let chunk = tokio::select! {
            b=r.chunk()=>b.map_err(|_|anyhow::anyhow!("Stream interrupted"))?,
            _=tokio::time::sleep(Duration::from_millis(200))=>continue
        };
        let Some(b) = chunk else { break };
        ensure!(b.len() as u64 <= a.size - pos, "Excess data");
        let permit=crate::fair::acquire(&j.batch,b.len());
        tokio::pin!(permit);
        loop {
            tokio::select! {
                _=&mut permit=>break,
                _=tokio::time::sleep(Duration::from_millis(100))=>ready(app,&j.id).await?,
            }
        }
        file.write_all(&b)?;
        tracker.add_transferred_bytes(b.len() as u64);
        pos += b.len() as u64;
        while limit > 0 && (pos - base) as f64 / limit as f64 > start.elapsed().as_secs_f64() {
            ready(app, &j.id).await?;
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        if tick.elapsed().as_millis() >= 350 {
            progress(
                app,
                j,
                a,
                "downloading",
                pos,
                ((pos - last) as f64 / tick.elapsed().as_secs_f64()) as u64,
                0,
            );
            tick = Instant::now();
            last = pos;
        }
    }
    drop(tx_guard);
    ensure!(pos == a.size, "Stream interrupted");
    file.sync_all()?;
    Ok(())
}
async fn cli_file(
    app: &tauri::AppHandle,
    j: &Job,
    spec: &Spec,
    key: &str,
    a: &Asset,
    tracker: &Arc<metrics::JobTracker>,
) -> Result<()> {
    ensure!(
        spec.folder.is_empty()
            && !spec.import
            && j.speed == 0
            && matches!(spec.revision_mode.as_str(), "" | "full")
            && (spec.resolved_folder.is_empty() || spec.resolved_folder == spec.revision),
        "CLI needs the standard full-revision layout and unlimited speed"
    );
    let id = j.id.clone();
    loop {
        {
            let _pause = (status(app, &id) == "pause").then(|| tracker.begin_pause());
            ready(app, &id).await?;
        }
        let (window, job, asset) = (app.clone(), j.clone(), a.clone());
        let prev = (Instant::now(), 0u64);
        let meter = Mutex::new(prev);
        let tx_tracker = tracker.clone();
        let _tx_guard = tracker.begin_transfer();
        let channel = tauri::ipc::Channel::new(move |body| {
            if let tauri::ipc::InvokeResponseBody::Json(line) = body {
                if let Some(n) = line
                    .trim_matches('"')
                    .strip_prefix('@')
                    .and_then(|t| t.parse::<u64>().ok())
                {
                    let mut p = meter.lock().unwrap();
                    let delta = n.saturating_sub(p.1);
                    tx_tracker.add_transferred_bytes(delta);
                    let speed = (delta as f64
                        / p.0.elapsed().as_secs_f64().max(0.01))
                        as u64;
                    *p = (Instant::now(), n);
                    progress(&window, &job, &asset, "downloading", n, speed, 0);
                }
            }
            Ok(())
        });
        let task = hub::hub_transfer(
            json!({"id":id,"url":spec.base(),"revision":spec.revision,"file":a.name,
            "token":key,"download":true,"cli":true,"dir":j.dir}),
            channel,
        );
        tokio::pin!(task);
        let result = loop {
            tokio::select! {
                done=&mut task=>break done,
                _=tokio::time::sleep(Duration::from_millis(200))=>{
                    if matches!(status(app,&id).as_str(),"pause"|"cancel"){
                        let _=hub::hub_transfer(json!({"id":id,"stop":true}),tauri::ipc::Channel::new(|_|Ok(()))).await;
                    }
                }
            }
        };
        match result {
            Ok(_) => return Ok(()),
            Err(e) if e == "Stopped" => continue,
            Err(e) => bail!("{e}"),
        }
    }
}

async fn fetch_one(
    app: tauri::AppHandle,
    c: Client,
    j: Arc<Job>,
    a: Asset,
    dir: PathBuf,
    key: Arc<String>,
    limit: u64,
    tracker: Arc<metrics::JobTracker>,
) -> Result<(String, String, bool)> {
    let spec = j.hub.as_ref().unwrap();
    ready(&app, &j.id).await?;
    let path = child(&dir, &a.name, !spec.import)?;
    let owned = !path.exists();
    if !owned {
        tracker.add_reused_bytes(a.size);
    }
    let reused=owned && !spec.import && !spec.cli && !child(&dir,&partial(&j,&a.name),false)?.exists() && crate::reuse::find(&app,&a,&path).await;
    if reused {tracker.add_reused_bytes(a.size);}
    if owned && !reused {
        ensure!(!spec.import, "Missing local file: {}", a.name);
        let part = child(&dir, &partial(&j, &a.name), false)?;
        if spec.cli {
            cli_file(&app, &j, spec, &key, &a, &tracker).await?;
        } else {
            // A new revision can reuse verified content from an older immutable snapshot
            // (legacy 40-char folders or folders identified by .codera-revision.json).
            if !part.exists() {
                if let Some(parent) = dir.parent() {
                    for item in fs::read_dir(parent)?.flatten().take(128) {
                        if item.path() == dir
                            || !regular(&item.path(), true).unwrap_or(false)
                        {
                            continue;
                        }
                        if identify_existing_revision(&item.path(), None, &spec.kind, &spec.repo)
                            .ok()
                            .flatten()
                            .is_none()
                        {
                            continue;
                        }
                        let Ok(prev) = child(&item.path(), &a.name, false) else {
                            continue;
                        };
                        if prev.metadata().is_ok_and(|m| m.len() == a.size)
                            && check(prev.clone(), a.clone()).await.is_ok()
                        {
                            ready(&app, &j.id).await?;
                            tokio::fs::copy(prev, &part).await?;
                            tracker.add_reused_bytes(a.size);
                            break;
                        }
                    }
                }
            }
            for attempt in 0..6 {
                ready(&app, &j.id).await?;
                let result = receive(&c, spec, &a, &key, &part, &app, &j, limit, &tracker).await;
                if let Err(e) = result {
                    let msg = e.to_string();
                    if attempt == 5
                        || !(msg.starts_with("Retry ")
                            || matches!(
                                msg.as_str(),
                                "Hub connection failed" | "Stream interrupted" | "Restart partial"
                            ))
                    {
                        return Err(e);
                    }
                    let delay = msg
                        .strip_prefix("Retry ")
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or(0)
                        .clamp(1 << attempt, 86400);
                    progress(
                        &app,
                        &j,
                        &a,
                        "retry",
                        part.metadata().map(|m| m.len()).unwrap_or(0),
                        0,
                        delay,
                    );
                    for _ in 0..delay * 5 {
                        ready(&app, &j.id).await?;
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                    continue;
                }
                progress(&app, &j, &a, "checking", a.size, 0, 0);
                let _proc = tracker.begin_processing();
                match check(part.clone(), a.clone()).await {
                    Ok(digest) => {
                        drop(_proc);
                        ready(&app, &j.id).await?;
                        ensure!(!path.try_exists()?, "File appeared during download");
                        fs::hard_link(&part, &path).or_else(|_| {
                            let mut target = fs::File::create_new(&path)?;
                            std::io::copy(&mut fs::File::open(&part)?, &mut target)?;
                            target.sync_all()
                        })?;
                        fs::remove_file(&part)?;
                        progress(&app, &j, &a, "done", a.size, 0, 0);
                        return Ok((a.name, digest, true));
                    }
                    Err(e) => {
                        drop(_proc);
                        fs::remove_file(&part)?;
                        if attempt >= 1 {
                            return Err(e);
                        }
                    }
                }
            }
        }
    }
    progress(&app, &j, &a, "checking", a.size, 0, 0);
    let _proc = tracker.begin_processing();
    let digest = check(path, a.clone()).await?;
    drop(_proc);
    progress(&app, &j, &a, "done", a.size, 0, 0);
    Ok((a.name, digest, owned))
}
pub(crate) async fn run(app: &tauri::AppHandle, j: &Job) -> Result<Value> {
    let spec = j.hub.as_ref().context("Missing Hub spec")?;
    ensure!(identifier(&j.id) && j.id.len() <= 64, "Invalid download id");
    let dir = root(j, spec, false)?;
    let created = !dir.exists();
    let _lock = try_lock_root(&dir)?;
    let mut names = HashSet::new();
    let files: Vec<_> = j.r.files.iter().filter(|a| a.selected).cloned().collect();
    ensure!(
        !files.is_empty()
            && files.iter().all(|a| relative(&a.name)
                && !a.name.to_lowercase().starts_with(".codera-")
                && names.insert(a.name.to_lowercase())),
        "Invalid file selection"
    );
    let db = database(app)?;
    let saved: Option<String> = db
        .query_row("SELECT body FROM history WHERE id=?1", [&j.id], |r| {
            r.get(0)
        })
        .optional()?;
    let old: Value = saved
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or(Value::Null);
    ensure!(
        old.is_null() || old["legacy"] == true || old["root"] == json!(dir),
        "Destination changed"
    );
    let tracker = metrics::JobTracker::start(old.get("summary"), spec.import);
    let mut row = json!({"job":j,"root":dir,"folder":dir,"state":"active","time":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs(),
        "owned":old.get("owned").cloned().unwrap_or(json!({})),"created":created||old["created"]==true});
    drop(db);
    save(app, &j.id, &row)?;
    app.emit("workspace", json!({"id":j.id,"folder":dir}))?;
    let result: Result<Value> = async {
        let key = Arc::new(token(app, &spec.account)?);
        root(j, spec, true)?;
        let mut need = 0u64;
        let mut bytes = 0u64;
        for a in &files {
            bytes = bytes.checked_add(a.size).context("Invalid size")?;
            if !child(&dir, &a.name, !spec.import)?.exists() {
                let pos = child(&dir, &partial(j, &a.name), false)?
                    .metadata()
                    .map_or(0, |m| m.len());
                need = need.saturating_add(a.size.saturating_sub(pos));
            }
        }
        if j.engine == "zip" {
            need = need.saturating_add(bytes)
        }
        ensure!(
            fs2::available_space(&dir)? >= need,
            "Insufficient disk space"
        );
        let c = client_hf()?;
        let width = if spec.cli {
            1
        } else {
            crate::fair::width(j.parallel,files.len())
        };
        let limit = if j.speed == 0 {
            0
        } else {
            (j.speed.saturating_mul(1024) / width as u64).max(1)
        };
        let mut hashes = BTreeMap::new();
        let mut pending = files.into_iter();
        let mut active = tokio::task::JoinSet::new();
        let shared = Arc::new(j.clone());
        let mut failure = None;
        loop {
            while failure.is_none() && active.len() < width {
                let Some(a) = pending.next() else { break };
                active.spawn(fetch_one(
                    app.clone(),
                    c.clone(),
                    shared.clone(),
                    a,
                    dir.clone(),
                    key.clone(),
                    limit,
                    tracker.clone(),
                ));
            }
            let Some(done) = active.join_next().await else {
                break;
            };
            match done.map_err(anyhow::Error::from).and_then(|r| r) {
                Ok((name, digest, owned)) => {
                    if owned {
                        row["owned"][&name] = json!(digest);
                        if let Err(e) = save(app, &j.id, &row) {
                            failure = Some(e);
                        }
                    }
                    hashes.insert(name, digest);
                }
                Err(e) => failure = Some(e),
            }
        }
        if let Some(e) = failure {
            return Err(e);
        }
        ready(app, &j.id).await?;
        let count = hashes.len();
        if j.engine == "zip" && !spec.import {
            let _slot = archives::compression_slot(j.eco).await?;
            ready(app, &j.id).await?;
            app.emit("phase", json!({"id":j.id,"phase":"packing"}))?;
            let _proc = tracker.begin_processing();
            let (root, job, input) = (dir.clone(), j.clone(), hashes.clone());
            let (name, digest) =
                tokio::task::spawn_blocking(move || storage::zip(&root, &job, &input)).await??;
            drop(_proc);
            row["owned"][&name] = json!(digest);
            hashes.insert(name, digest);
        }
        Ok(json!({"path":dir,"hashes":hashes,"bytes":bytes,"count":count,"kind":spec.kind}))
    }
    .await;
    let outcome = match &result {
        Ok(v) => {
            row["state"] = json!("done");
            row["result"] = v.clone();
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
    row["summary"] = json!(tracker.finalize(outcome));
    save(app, &j.id, &row)?;
    if outcome == "done" {
        // Direct targets can be shared with unrelated repositories. Imports are read-only.
        if !spec.import && (!spec.direct_target || !spec.resolved_root.is_empty()) && !j.r.files.iter().any(|a|a.name.eq_ignore_ascii_case("Project.crdb")) {
            crate::crdb::project(&dir,&spec.repo,&spec.revision,"hub",&json!({"provider":"huggingface","kind":spec.kind,"bytes":row["result"]["bytes"]}),&row["result"]["hashes"])?;
            crate::crdb::checkpoint(app,&dir,&spec.repo)?;
        }
        if let Ok(conn) = database(app) {
            let binding = json!({
                "kind": spec.kind,
                "repo": spec.repo,
                "revision": spec.revision,
                "revisionRef": if spec.revision_ref.is_empty() { &j.branch } else { &spec.revision_ref },
                "layoutMode": if spec.layout_mode.is_empty() { "legacy" } else { &spec.layout_mode },
                "directTarget": spec.direct_target,
                "selectionMode": if spec.selection_mode.is_empty() { "manual" } else { &spec.selection_mode },
                "selectedFiles": j.r.files.iter().filter(|a| a.selected).map(|a| &a.name).collect::<Vec<_>>(),
                "updatedAt": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
            });
            let _ = upsert_binding(&conn, &dir, &binding);
        }
    }
    result
}
