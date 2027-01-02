use super::*;
use std::time::Instant;
use tokio::time::sleep;
const BLOCK: u64 = 2 * 1024 * 1024;

fn header(r: &reqwest::Response, k: &str) -> String {
    r.headers()
        .get(k)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned()
}
pub(super) fn rate_delay(r: &reqwest::Response) -> Option<u64> {
    let wait = header(r, "retry-after").parse::<u64>().ok().or_else(|| {
        if header(r, "x-ratelimit-remaining") != "0" {
            return None;
        }
        Some(
            header(r, "x-ratelimit-reset")
                .parse::<u64>()
                .ok()?
                .saturating_sub(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .ok()?
                        .as_secs(),
                ),
        )
    });
    wait.map(|v| v.max(1))
}
fn valid_range(line: &str, start: u64, end: u64, total: u64) -> bool {
    line == format!("bytes {start}-{end}/{total}") && start <= end && end < total
}
async fn slice(c: Client, url: String, start: u64, end: u64, total: u64) -> Result<Vec<u8>> {
    let r = accounts::get(&c, &url).await?
        .header("Range", format!("bytes={start}-{end}"))
        .send()
        .await?;
    let mut r = accounts::download_response(r).await?;
    ensure!(
        r.status() == 206 && valid_range(&header(&r, "content-range"), start, end, total),
        "fallback"
    );
    let len = (end - start + 1) as usize;
    let mut buf = Vec::with_capacity(len);
    while let Some(b) = r.chunk().await? {
        ensure!(buf.len() + b.len() <= len, "fallback");
        buf.extend_from_slice(&b)
    }
    ensure!(buf.len() == len, "fallback");
    Ok(buf)
}
// Commit ranges in order. Only contiguous verified-length bytes survive an interruption.
async fn segmented(
    c: &Client,
    a: &Asset,
    out: &mut fs::File,
    mut pos: u64,
    lanes: usize,
    tick: &mut impl FnMut(u64),
    tracker: Option<&std::sync::Arc<metrics::JobTracker>>,
) -> Result<()> {
    let mut tasks = tokio::task::JoinSet::new();
    let mut pending = std::collections::BTreeMap::new();
    let mut next = pos;
    let mut window = lanes.min(2);
    let mut block = BLOCK;
    let mut sample = Instant::now();
    let mut sample_bytes = 0u64;
    while pos < a.size {
        while next < a.size && tasks.len() + pending.len() < window {
            let start = next;
            next = next.saturating_add(block).min(a.size);
            let req = slice(c.clone(), a.url.clone(), start, next - 1, a.size);
            tasks.spawn(async move { (start, req.await) });
        }
        let (index, data) = tasks.join_next().await.context("Missing segment")??;
        let data=data?;
        sample_bytes+=data.len() as u64;
        pending.insert(index, data);
        if sample.elapsed()>=Duration::from_millis(1000) {
            let rate=sample_bytes as f64/sample.elapsed().as_secs_f64();
            if rate<512.0*1024.0 {
                window=window.saturating_sub(1).max(1);
                block=BLOCK/4;
            } else {
                block=if rate<2.0*1024.0*1024.0 {BLOCK/2} else {BLOCK};
                window=(window+1).min(lanes);
            }
            sample=Instant::now();
            sample_bytes=0;
        } else if block==BLOCK {window=(window+1).min(lanes)}
        while let Some(data) = pending.remove(&pos) {
            fair::consume(data.len()).await;
            out.write_all(&data)?;
            if let Some(tr) = tracker {
                tr.add_transferred_bytes(data.len() as u64);
            }
            pos += data.len() as u64;
            tick(pos)
        }
    }
    Ok(())
}
// Hashing and ZIP validation may read many GiB. Keep the Tokio workers available
// for other transfers, control commands and timeout handling.
async fn verify_file(path: &Path, asset: &Asset) -> Result<String> {
    let path = path.to_owned();
    let asset = asset.clone();
    tokio::task::spawn_blocking(move || verify(&path, &asset)).await?
}

async fn transfer(
    c: &Client,
    a: &Asset,
    path: &Path,
    lanes: usize,
    limit: u64,
    mut emit: impl FnMut(&str, u64, u64, u64, u64),
    tracker: Option<&std::sync::Arc<metrics::JobTracker>>,
) -> Result<String> {
    ensure!(!path.is_symlink(), "Unsafe target");
    if path.exists() {
        let n = path.metadata()?.len();
        if let Some(tr) = tracker {
            tr.add_reused_bytes(n);
        }
        emit("checking", n, n, 0, 0);
        let _proc = tracker.map(|tr| tr.begin_processing());
        let d = verify_file(path, a).await?;
        drop(_proc);
        emit("done", n, n, 0, 0);
        return Ok(d);
    }
    let part = path.with_file_name(format!(".{}.partial", a.name));
    let tag = path.with_file_name(format!(
        ".{}.validator.partial",
        crate::hex_digest(Sha256::digest(a.name.as_bytes()))
    ));
    let mut failures = 0u32;
    let mut corrupt = 0;
    let mut concurrency = lanes;
    // Each API range request consumes quota and obtains a fresh signed redirect.
    // Stream once, requesting a range only to recover a broken transfer.
    let mut split = lanes > 1 && limit == 0 && a.size >= 8 * 1024 * 1024
        && !a.digest.is_empty() && Url::parse(&a.url)?.host_str() != Some("api.github.com");
    loop {
        ensure!(!part.is_symlink() && !tag.is_symlink(), "Unsafe partial");
        let mut pos = part.metadata().map(|m| m.len()).unwrap_or_default();
        let before = pos;
        let mut total = a.size;
        emit("connecting", pos, total, 0, 0);
        let result: Result<String> = async {
            let mut streamed=None;
            if a.source || pos != a.size || pos == 0 {
                let validator = fs::read_to_string(&tag).unwrap_or_default();
                if pos > a.size && !a.source || (a.digest.is_empty() && validator.is_empty()) {
                    pos = 0
                }
                let mut stream = None;
                if !split {
                    let mut req = accounts::get(c, &a.url).await?;
                    if pos > 0 {
                        req = req.header("Range", format!("bytes={pos}-"));
                        if !validator.is_empty() {
                            req = req.header("If-Range", &validator)
                        }
                    }
                    let r = accounts::send(req).await?;
                    if r.status() == 416 && pos > 0 {
                        fs::remove_file(&part)?;
                        bail!("retry range")
                    }
                    let r = accounts::download_response(r).await?;
                    if r.status() == 206 {
                        let line = header(&r, "content-range");
                        total = line
                            .split('/')
                            .last()
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(0);
                        ensure!(
                            total > 0
                                && (a.source || total == a.size)
                                && valid_range(&line, pos, total - 1, total),
                            "Invalid Content-Range"
                        );
                        // A partial response to If-Range may omit the original ETag.
                        // Keep the prefix when the final SHA-256 can prove the result.
                        let received = header(&r, "etag");
                        if !validator.is_empty()
                            && received != validator
                            && (!received.is_empty() || a.digest.is_empty())
                        {
                            fs::remove_file(&part)?;
                            bail!("retry changed")
                        }
                    } else {
                        pos = 0;
                        let etag = header(&r, "etag");
                        if tag.exists() {
                            fs::remove_file(&tag)?
                        }
                        if part.exists() {
                            fs::remove_file(&part)?
                        }
                        if etag.starts_with('"') {
                            fs::write(&tag, etag)?
                        }
                        if let Some(len) = r.content_length() {
                            ensure!(a.source || len == a.size, "Asset size changed");
                            total = len
                        }
                    }
                    emit("downloading", pos, total, 0, 0);
                    stream = Some(r)
                }
                let mut out = fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .append(pos > 0)
                    .truncate(pos == 0)
                    .open(&part)?;
                let start = Instant::now();
                let initial = pos;
                let mut last = start;
                let mut sampled = pos;
                let mut tick = |n: u64| {
                    if last.elapsed() >= Duration::from_millis(350) {
                        emit(
                            "downloading",
                            n,
                            total,
                            ((n - sampled) as f64 / last.elapsed().as_secs_f64()) as u64,
                            0,
                        );
                        last = Instant::now();
                        sampled = n;
                    }
                };
                let _tx = tracker.map(|tr| tr.begin_transfer());
                if let Some(mut r) = stream {
                    // Only trust a complete stream with a published hash. Resumes
                    // and ZIP files still go through the full disk validator.
                    let mut digest=(pos==0 && !a.digest.is_empty() && !a.name.to_ascii_lowercase().ends_with(".zip")).then(Sha256::new);
                    while let Some(chunk) = r.chunk().await? {
                        pos += chunk.len() as u64;
                        ensure!(total == 0 || pos <= total, "Excess data");
                        fair::consume(chunk.len()).await;
                        out.write_all(&chunk)?;
                        if let Some(h)=&mut digest {h.update(&chunk);}
                        if let Some(tr) = tracker {
                            tr.add_transferred_bytes(chunk.len() as u64);
                        }
                        if limit > 0 {
                            sleep(
                                Duration::from_secs_f64((pos - initial) as f64 / limit as f64)
                                    .saturating_sub(start.elapsed()),
                            )
                            .await
                        }
                        tick(pos)
                    }
                    ensure!(total == 0 || pos == total, "retry incomplete");
                    streamed=digest.map(|h|(pos,hex_digest(h.finalize())));
                } else {
                    segmented(c, a, &mut out, pos, concurrency, &mut tick, tracker).await?
                }
                drop(_tx);
                out.sync_all()?;
            }
            let n = part.metadata()?.len();
            emit("checking", n, n, 0, 0);
            let _proc = tracker.map(|tr| tr.begin_processing());
            let verified=match streamed {
                Some((len,d)) if n>0 && n==len && (a.source || n==a.size) && a.digest.eq_ignore_ascii_case(&format!("sha256:{d}"))=>Ok(d),
                _=>verify_file(&part,a).await,
            };
            let d = match verified {
                Ok(d) => d,
                Err(e) => {
                    corrupt += 1;
                    fs::remove_file(&part)?;
                    if corrupt >= 3 {
                        return Err(e);
                    }
                    split = false;
                    bail!("retry integrity")
                }
            };
            if tag.exists() {
                fs::remove_file(&tag)?
            }
            ensure!(!path.exists(), "Target conflict");
            fs::rename(&part, path)?;
            emit("done", n, n, 0, 0);
            Ok(d)
        }
        .await;
        match result {
            Ok(d) => return Ok(d),
            Err(e) => {
                let msg = e.to_string();
                if msg == "fallback" {
                    split = false;
                    continue;
                }
                let wait = msg
                    .strip_prefix("wait ")
                    .and_then(|v| v.parse::<u64>().ok());
                if !(msg.starts_with("retry ")
                    || wait.is_some()
                    || e.downcast_ref::<reqwest::Error>()
                        .is_some_and(|e| !e.is_builder() && !e.is_redirect()))
                {
                    return Err(e);
                }
                let saved = part.metadata().map(|m| m.len()).unwrap_or_default();
                failures = if saved > before {
                    1
                } else {
                    (failures + 1).min(6)
                };
                if split {
                    concurrency = (concurrency / 2).max(1);
                    split = concurrency > 1 && wait.is_none();
                }
                let delay = wait.unwrap_or(1 << (failures - 1));
                emit("retry", saved, total, 0, delay);
                sleep(Duration::from_secs(delay.min(86400))).await;
            }
        }
    }
}
pub(super) async fn fetch(
    app: &tauri::AppHandle,
    c: &Client,
    j: &Job,
    a: &Asset,
    path: &Path,
    lanes: usize,
    limit: u64,
    tracker: Option<std::sync::Arc<metrics::JobTracker>>,
) -> Result<String> {
    ensure!(official(&Url::parse(&a.url)?), "Untrusted host");
    if !path.exists() && !path.with_file_name(format!(".{}.partial",a.name)).exists() {
        ready(app,&j.id).await?;
        reuse::find(app,a,path).await;
    }
    let source = a.source && a.size == 0;
    let estimate = std::sync::atomic::AtomicU64::new(if source {
        estimate::hint(&j.batch).unwrap_or(0)
    } else { 0 });
    let unknown = tokio::sync::Notify::new();
    let mut known = a.size;
    let task = fair::PROJECT.scope(j.batch.clone(), controlled(c, a, path, lanes, limit, || status(app, &j.id), |state,done,size,rate,wait| {
        if size > 0 || state == "downloading" { known = size; }
        if source && size == 0 && state == "downloading" { unknown.notify_one(); }
        if source && state == "done" { estimate::remember(&j.batch,done); }
        crate::fair::progress(&app,json!({"id":j.id,"file":a.name,"state":state,"done":done,
            "size":known,"estimate":estimate.load(std::sync::atomic::Ordering::Relaxed),"rate":rate,"wait":wait}));
    }, tracker.as_ref()));
    let probe = async {
        unknown.notified().await;
        if estimate::hint(&j.batch).is_some() || accounts::skip_optional_request() { return; }
        estimate::remember(&j.batch, 0);
        if let Ok(Some(n)) = tokio::time::timeout(Duration::from_secs(6),estimate::lookup(c,&a.url)).await {
            let n = n.estimated;
            estimate.store(n,std::sync::atomic::Ordering::Relaxed);
            estimate::remember(&j.batch,n);
        }
    };
    tokio::pin!(task);
    tokio::select! {
        result = &mut task => result,
        _ = probe => task.await,
    }
}
async fn controlled(
    c: &Client,
    a: &Asset,
    path: &Path,
    lanes: usize,
    limit: u64,
    control: impl Fn() -> String,
    mut emit: impl FnMut(&str, u64, u64, u64, u64),
    tracker: Option<&std::sync::Arc<metrics::JobTracker>>,
) -> Result<String> {
    loop {
        match control().as_str() {
            "pause" => {
                let _pause = tracker.map(|tr| tr.begin_pause());
                // The writer is closed here. Capture the committed prefix, not the
                // previous throttled progress event, before waiting for resume.
                let part = path.with_file_name(format!(".{}.partial", a.name));
                let saved = part.metadata().map(|m| m.len()).unwrap_or(0);
                emit("paused", saved, a.size, 0, 0);
                while control() == "pause" {
                    sleep(Duration::from_millis(100)).await;
                }
                continue;
            }
            "cancel" => bail!("Cancelled"),
            _ => {}
        }
        // Dropping a spawn_blocking future does not stop the file reader. Wait
        // for that read before allowing cleanup or a new writer on the same file.
        use std::sync::atomic::{AtomicBool, Ordering};
        let checking = AtomicBool::new(false);
        let task = transfer(c, a, path, lanes, limit, |state, n, total, rate, wait| {
            checking.store(state == "checking", Ordering::Relaxed);
            emit(state, n, total, rate, wait);
        }, tracker);
        tokio::pin!(task);
        loop {
            tokio::select! {
                result = &mut task => return result.with_context(|| a.name.clone()),
                _ = sleep(Duration::from_millis(100)) => {
                    if !checking.load(Ordering::Relaxed)
                        && matches!(control().as_str(), "pause" | "cancel")
                    {
                        break;
                    }
                }
            }
        }
    }
}
#[cfg(test)]
include!("network_tests.rs");

#[cfg(test)]
mod workload {
    use super::*;
    #[tokio::test(flavor="multi_thread",worker_threads=4)]
    async fn local_stress()->Result<()>{
        if std::env::var("CODERA_LOCAL_STRESS").as_deref()!=Ok("1"){return Ok(())}
        use std::net::TcpListener;
        let root=new_dir(&std::env::temp_dir(),"stress")?;
        let start=Instant::now();
        let size=20_u64*1024*1024*1024;
        ensure!(fs2::available_space(&root)?>size+4*1024*1024*1024u64,"Disk space");
        let server=TcpListener::bind("127.0.0.1:0")?;
        let url=format!("http://{}",server.local_addr()?);
        let writer=std::thread::spawn(move||->Result<()>{
            let(mut stream,_)=server.accept()?;
            stream.set_write_timeout(Some(Duration::from_secs(60)))?;
            let mut request=[0u8;2048];
            let _=stream.read(&mut request)?;
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n")?;
            let block=vec![7u8;1024*1024];
            for _ in 0..size/block.len() as u64{stream.write_all(&block)?}
            Ok(())
        });
        let client=Client::builder().no_proxy().build()?;
        let a=Asset{name:"stress.bin".into(),url,size,digest:String::new(),source:false,selected:true};
        let target=root.join(&a.name);
        let d=fair::PROJECT.scope("stress".into(),transfer(&client,&a,&target,1,0,|_,_,_,_,_|{},None)).await?;
        writer.join().unwrap()?;
        assert_eq!(target.metadata()?.len(),size);
        assert_eq!(d.len(),64);
        eprintln!("20 GiB loopback including disk SHA256: {:?}",start.elapsed());
        fs::remove_file(target)?;
        let t=Instant::now();
        let mut projects=tokio::task::JoinSet::new();
        for i in 0..10 {
            let dir=new_dir(&root,&format!("project-{i}"))?;
            projects.spawn(async move{
                for k in 0..1000{
                    fair::acquire(&format!("p{i}"),1024).await;
                    fs::write(dir.join(format!("{k}.txt")),[i as u8;1024])?;
                }
                let mut files=0;
                for entry in fs::read_dir(&dir)?{
                    assert_eq!(fs::read(entry?.path())?,[i as u8;1024]);
                    files+=1;
                }
                assert_eq!(files,1000);
                Ok::<_,anyhow::Error>(())
            });
        }
        while let Some(result)=projects.join_next().await{result??;}
        eprintln!("10 concurrent projects, 10000 local files: {:?}",t.elapsed());
        fs::remove_dir_all(root)?;
        Ok(())
    }
}

#[cfg(test)]
#[tokio::test(flavor="multi_thread",worker_threads=4)]
async fn ten_parallel_loopback_projects()->Result<()>{
    use std::net::TcpListener;
    let dir=new_dir(&std::env::temp_dir(),"ten-projects")?;
    let server=TcpListener::bind("127.0.0.1:0")?;
    let host=server.local_addr()?;
    let size=512*1024;
    let writer=std::thread::spawn(move||->Result<()>{
        let mut clients=vec![];
        for _ in 0..10{
            let (mut socket,_)=server.accept()?;
            socket.set_read_timeout(Some(Duration::from_secs(10)))?;
            socket.set_write_timeout(Some(Duration::from_secs(10)))?;
            let mut buf=[0u8;1024];let _=socket.read(&mut buf)?;
            clients.push(socket);
        }
        for socket in &mut clients{
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n")?;
        }
        for _ in 0..32{
            for socket in &mut clients{socket.write_all(&[1u8;16384])?;}
        }
        Ok(())
    });
    let c=Client::builder().no_proxy().build()?;
    let digest=format!("sha256:{}",hex_digest(Sha256::digest(vec![1u8;size])));
    let mut requests=tokio::task::JoinSet::new();
    let start=Instant::now();
    fair::set_bandwidth(2048);
    for i in 0..10{
        let a=Asset{name:format!("file{i}"),url:format!("http://{host}/{i}"),size:size as u64,digest:digest.clone(),source:false,selected:true};
        let path=dir.join(&a.name);
        let client=c.clone();
        requests.spawn(async move{
            let d=fair::PROJECT.scope(format!("parallel-{i}"),transfer(&client,&a,&path,1,0,|_,_,_,_,_|{},None)).await?;
            ensure!(format!("sha256:{d}")==a.digest,"hash");
            Ok::<_,anyhow::Error>(start.elapsed())
        });
    }
    let mut times=vec![];
    while let Some(result)=requests.join_next().await{times.push(result??);}
    fair::set_bandwidth(0);
    writer.join().unwrap()?;
    assert_eq!(times.len(),10);
    eprintln!("Ten loopback projects, 2 MiB/s shared: {times:?}");
    ensure!(start.elapsed()>=Duration::from_secs(2),"Shared cap ignored");
    fs::remove_dir_all(dir)?;
    Ok(())
}
