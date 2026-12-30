//! Watchlist services. The Windows notification and the independent public-site
//! downloader do not run shell commands or share GitHub authentication.
use super::*;
use std::net::{IpAddr, SocketAddr};
use windows_sys::Win32::UI::{
    Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIIF_INFO, NIIF_RESPECT_QUIET_TIME, NIM_ADD,
        NIM_DELETE, NOTIFYICONDATAW,
    },
    WindowsAndMessaging::{LoadIconW, IDI_INFORMATION},
};

fn wide<const N: usize>(text: &str) -> [u16; N] {
    let mut buf = [0; N];
    let mut next = 0;
    for ch in text.chars().filter(|c| !c.is_control()) {
        if next + ch.len_utf16() >= N {
            break;
        }
        next += ch.encode_utf16(&mut buf[next..]).len();
    }
    buf
}

#[tauri::command]
pub fn watch_notify(window: tauri::WebviewWindow, message: String) -> Result<(), String> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(3000);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let hwnd = window.hwnd().map_err(|e| e.to_string())?.0;
    // SAFETY: the HWND belongs to this app, the shared system icon is never
    // destroyed by us, and Shell copies both null-terminated strings on return.
    let data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: id,
        uFlags: NIF_ICON | NIF_INFO,
        hIcon: unsafe { LoadIconW(std::ptr::null_mut(), IDI_INFORMATION) },
        dwInfoFlags: NIIF_INFO | NIIF_RESPECT_QUIET_TIME,
        szInfoTitle: wide("GitHub Release Archivist"),
        szInfo: wide(&message),
        ..Default::default()
    };
    if unsafe { Shell_NotifyIconW(NIM_ADD, &data) } == 0 {
        return Err("Windows notification unavailable".into());
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(18)).await;
        if let Ok(handle) = window.hwnd() {
            let data = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: handle.0,
                uID: id,
                ..Default::default()
            };
            // SAFETY: delete only the app-owned icon identified by HWND and ID.
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub async fn watch_compare(repo: String, base: String, head: String) -> Result<Value, String> {
    async {
        let repo = repository(&repo)?;
        for tag in [&base, &head] {
            ensure!(!tag.is_empty() && !tag.contains("..") && !tag.chars().any(char::is_control), "Invalid tag");
        }
        let c = client()?;
        let mut commits = Vec::new();
        let mut total = 0;
        for page in 1..=10 {
            let key = format!("{repo}/compare/{}...{}?per_page=100&page={page}", segment(&base), segment(&head));
            let result = api(&c, &key).await?;
            let items = result["commits"].as_array().context("Missing commit list")?;
            total = result["total_commits"].as_u64().unwrap_or(items.len() as u64);
            commits.extend(items.iter().map(|x| json!({
                "sha": s(x, "sha"),
                "message": s(&x["commit"], "message").lines().next().unwrap_or("").chars().take(300).collect::<String>()
            })));
            if items.len() < 100 || commits.len() as u64 >= total { break; }
        }
        Ok::<_, anyhow::Error>(json!({"total": total,"commits":commits}))
    }.await.map_err(|e| e.to_string())
}

// Opt-in update checks on public HTTPS sites only. Pin DNS results and repeat
// all checks on every redirect. Never attach cookies or GitHub credentials.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            !v.is_private()
                && !v.is_loopback()
                && !v.is_link_local()
                && !v.is_documentation()
                && a != 0
                && a < 224
                && !(a == 100 && (64..=127).contains(&b))
                && !(a == 192 && ((b == 0 && c == 0) || (b == 88 && c == 99)))
                && !(a == 198 && (18..=19).contains(&b))
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            (0x2000..=0x3fff).contains(&s[0])
                && s[0] != 0x2002
                && !(s[0] == 0x2001 && (s[1] == 0xdb8 || s[1] < 0x200))
        }
    }
}

fn check_url(url: &Url) -> Result<()> {
    ensure!(
        url.scheme() == "https"
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none()
            && url
                .domain()
                .is_some_and(|host| host.contains('.') && !host.ends_with(".local")),
        "Use a public HTTPS domain without embedded credentials"
    );
    Ok(())
}

async fn request(mut url: Url, method: reqwest::Method) -> Result<reqwest::Response> {
    for _ in 0..6 {
        check_url(&url)?;
        let host = url.domain().unwrap();
        let addrs: Vec<SocketAddr> = tokio::time::timeout(
            Duration::from_secs(10),
            tokio::net::lookup_host((host, 443)),
        )
        .await??
        .collect();
        ensure!(
            !addrs.is_empty() && addrs.iter().all(|addr| public(addr.ip())),
            "Non-public destination"
        );
        let c = Client::builder()
            .user_agent(concat!("GitHub-Release-Archivist/", env!("CARGO_PKG_VERSION")))
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(25))
            .resolve_to_addrs(host, &addrs)
            .build()?;
        let response = c
            .request(method.clone(), url.clone())
            .send()
            .await
            .map_err(|e| e.without_url())?;
        if response.status().is_redirection() {
            let target = response
                .headers()
                .get(reqwest::header::LOCATION)
                .context("Missing redirect")?
                .to_str()?;
            url = url.join(target)?;
        } else {
            ensure!(
                response.status() == reqwest::StatusCode::OK,
                "Website returned {}",
                response.status()
            );
            return Ok(response);
        }
    }
    bail!("Too many redirects")
}

fn locate(base: &Url, html: &str, pattern: &str) -> Result<Url> {
    ensure!(
        !pattern.trim().is_empty() && pattern.len() <= 512,
        "Invalid link filter"
    );
    let filter = regex::RegexBuilder::new(pattern)
        .size_limit(512 * 1024)
        .build()?;
    let href = regex::Regex::new(r#"(?i)<a\s+[^>]*?\bhref\s*=\s*["']([^"']+)["']"#)?;
    for m in href.captures_iter(html) {
        let Some(link) = base.join(&m[1].replace("&amp;", "&")).ok() else {
            continue;
        };
        if check_url(&link).is_ok() && filter.is_match(link.path()) {
            return Ok(link);
        }
    }
    bail!("No matching download link")
}

struct Part(PathBuf);
impl Drop for Part {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

const MAX_DOWNLOAD: u64 = 2 * 1024 * 1024 * 1024;

fn extract(input: &Path, dest: &Path, target: &str) -> Result<()> {
    ensure!(
        safe(target) == target && !target.is_empty(),
        "Specify a single file name"
    );
    let mut source = fs::File::open(input)?;
    let mut magic = [0; 2];
    source.read_exact(&mut magic)?;
    std::io::Seek::rewind(&mut source)?;
    if magic == [0x1f, 0x8b] {
        // Never unpack archive paths. Scan a bounded stream for one regular
        // member and copy only its data into the private staging file.
        let stream =
            flate2::read::GzDecoder::new(std::io::BufReader::new(source)).take(MAX_DOWNLOAD + 1);
        let mut archive = tar::Archive::new(stream);
        let mut found = false;
        for entry in archive.entries()? {
            let mut entry = entry?;
            if entry.path()?.file_name() != Some(std::ffi::OsStr::new(target)) {
                continue;
            }
            ensure!(
                !found && entry.header().entry_type().is_file(),
                "Ambiguous or non-regular tar entry"
            );
            let size = entry.size();
            ensure!(
                (1..=MAX_DOWNLOAD).contains(&size),
                "Unsupported tar entry size"
            );
            let mut file = fs::File::create_new(dest)?;
            ensure!(
                std::io::copy(&mut entry, &mut file)? == size,
                "Incomplete tar entry"
            );
            file.sync_all()?;
            found = true;
        }
        let mut stream = archive.into_inner();
        std::io::copy(&mut stream, &mut std::io::sink())?;
        ensure!(stream.limit() > 0, "Unpacked archive exceeds 2 GiB");
        ensure!(found, "File not found in tar.gz");
        return Ok(());
    }
    let mut zip = zip::ZipArchive::new(source)?;
    let mut matched = None;
    for entry in zip.file_names() {
        let name = entry?;
        if name.rsplit('/').next() == Some(target) {
            ensure!(matched.is_none(), "Multiple matching files in ZIP");
            matched = Some(name.into_owned());
        }
    }
    let inner_name = matched.context("File not found in ZIP")?;
    let inner = zip.by_name(&inner_name)?;
    let size = inner.size();
    ensure!(
        inner.is_file() && !inner.is_symlink() && (1..=MAX_DOWNLOAD).contains(&size),
        "Unsupported ZIP entry"
    );
    let mut file = fs::File::create_new(dest)?;
    let n = std::io::copy(&mut inner.take(size + 1), &mut file)?;
    ensure!(n == size, "Incomplete ZIP entry");
    file.sync_all()?;
    Ok(())
}

async fn download(
    url: Url,
    dir: PathBuf,
    extract_name: String,
    expected: String,
) -> Result<PathBuf> {
    use tokio::io::AsyncWriteExt;
    ensure!(
        dir.is_absolute() && dir.is_dir(),
        "Choose an existing directory"
    );
    ensure!(
        expected.is_empty()
            || expected.len() == 64 && expected.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid SHA-256"
    );
    ensure!(
        extract_name.is_empty() || safe(&extract_name) == extract_name,
        "Specify a single file name"
    );
    let mut response = request(url.clone(), reqwest::Method::GET).await?;
    ensure!(
        !response
            .headers()
            .get("content-type")
            .and_then(|s| s.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains("text/html"),
        "Expected a file, received an HTML page"
    );
    let size = response.content_length();
    ensure!(
        size.unwrap_or(1) <= MAX_DOWNLOAD,
        "Large download exceeds 2 GiB"
    );
    let name = safe(
        url.path_segments()
            .and_then(|mut p| p.next_back())
            .filter(|s| !s.is_empty())
            .context("Missing file name")?,
    );
    let file_name = if extract_name.is_empty() {
        name
    } else {
        safe(&extract_name)
    };
    let partial = dir.join(format!(".{}.partial", uuid::Uuid::new_v4()));
    let file_handle = tokio::fs::File::create_new(&partial).await?;
    let part = Part(partial);
    let mut file = tokio::io::BufWriter::with_capacity(256 * 1024, file_handle);
    let mut count = 0;
    let mut hash = Sha256::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.without_url())? {
        count += chunk.len() as u64;
        ensure!(count <= MAX_DOWNLOAD, "Large download exceeds 2 GiB");
        file.write_all(&chunk).await?;
        hash.update(chunk);
    }
    file.flush().await?;
    file.get_ref().sync_all().await?;
    drop(file);
    ensure!(
        count > 0 && size.is_none_or(|n| n == count),
        "Incomplete download"
    );
    let hash = format!("{:x}", hash.finalize());
    ensure!(
        expected.is_empty() || hash.eq_ignore_ascii_case(&expected),
        "SHA-256 mismatch"
    );
    tokio::task::spawn_blocking(move || -> Result<PathBuf> {
        let output = if extract_name.is_empty() {
            part
        } else {
            let extracted = Part(dir.join(format!(".{}.partial", uuid::Uuid::new_v4())));
            extract(&part.0, &extracted.0, &extract_name)?;
            extracted
        };
        // Preserve Windows' Internet-zone warning for downloads and extracted files
        // on file systems supporting alternate streams (e.g. NTFS).
        let mut zone = output.0.as_os_str().to_owned();
        zone.push(":Zone.Identifier");
        if let Ok(mut stream) = fs::File::create_new(zone) {
            stream.write_all(b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
        }
        let group = new_dir(&dir, "Website updates")?;
        let target = group.join(file_name);
        if let Err(err) = fs::rename(&output.0, &target) {
            let _ = fs::remove_dir(&group);
            return Err(err.into());
        }
        Ok(target)
    })
    .await?
}

#[tauri::command]
pub async fn watch_website(
    page: String,
    filter: String,
    previous: String,
    destination: Option<String>,
    extract_name: String,
    digest: String,
) -> Result<Value, String> {
    async {
        let base = Url::parse(&page)?;
        check_url(&base)?;
        ensure!(
            base.query().is_none(),
            "Use a public page without query parameters"
        );
        let link = if filter.trim().is_empty() {
            base
        } else {
            let mut response = request(base, reqwest::Method::GET).await?;
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await.map_err(|e| e.without_url())? {
                ensure!(
                    bytes.len() + chunk.len() <= 4 * 1024 * 1024,
                    "Web page exceeds 4 MiB"
                );
                bytes.extend_from_slice(&chunk);
            }
            let root = response.url().clone();
            let rule = filter.clone();
            tokio::task::spawn_blocking(move || {
                locate(&root, &String::from_utf8_lossy(&bytes), &rule)
            })
            .await??
        };
        let response = request(link.clone(), reqwest::Method::HEAD).await?;
        let marker = ["etag", "last-modified"]
            .into_iter()
            .find_map(|k| response.headers().get(k)?.to_str().ok());
        ensure!(
            marker.is_some() || !filter.trim().is_empty(),
            "Direct download needs an ETag or Last-Modified header"
        );
        let signature = format!(
            "{:x}",
            Sha256::digest(format!(
                "{}{}|{}",
                link.origin().ascii_serialization(),
                link.path(),
                marker.unwrap_or("")
            ))
        );
        let label = link
            .path_segments()
            .and_then(|mut p| p.next_back())
            .unwrap_or_default()
            .to_string();
        let path = match destination {
            Some(dir) if previous != signature => {
                Some(download(link, PathBuf::from(dir), extract_name, digest).await?)
            }
            _ => None,
        };
        Ok::<_, anyhow::Error>(json!({"signature":signature,"label":label,"path":path}))
    }
    .await
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_boundary() {
        assert_eq!(wide::<3>("a😄"), [97, 0, 0]);
        assert_eq!(wide::<4>("a\nbcdef"), [97, 98, 99, 0]);
    }
    #[test]
    fn public_updates_only() -> Result<()> {
        for ip in [
            "127.0.0.1",
            "10.4.2.1",
            "::1",
            "169.254.169.254",
            "100.64.0.1",
            "::ffff:127.0.0.1",
            "fd00::4",
        ] {
            assert!(!public(ip.parse()?));
        }
        let base = Url::parse("https://example.org/releases/")?;
        for url in [
            "file:///C:/foo",
            "https://localhost/",
            "http://example.org/",
            "https://a:b@example.org/",
            "https://example.org:4040/",
        ] {
            assert!(check_url(&Url::parse(url)?).is_err());
        }
        let html = r#"<a href="http://remote.example/test.zip"></a><a href='v2-win.zip'></a><a href='v1-win.zip'></a>"#;
        assert_eq!(
            locate(&base, html, r"-win\.zip$")?.as_str(),
            "https://example.org/releases/v2-win.zip"
        );
        assert!(locate(&base, html, ".dmg$").is_err());
        Ok(())
    }
    #[test]
    fn extract_exact_file() -> Result<()> {
        let dir = new_dir(&std::env::temp_dir(), "WatchTest")?;
        let path = dir.join("tool.zip");
        let out = dir.join("tool.exe");
        let mut z = zip::ZipWriter::new(fs::File::create_new(&path)?);
        z.start_file("a/tool.exe", zip::write::SimpleFileOptions::default())?;
        z.write_all(b"test")?;
        z.finish()?;
        assert!(extract(&path, &out, "../tool.exe").is_err());
        extract(&path, &out, "tool.exe")?;
        assert_eq!(fs::read(&out)?, b"test");
        fs::remove_file(&out)?;
        fs::remove_file(&path)?;
        let compress = flate2::write::GzEncoder::new(
            fs::File::create_new(&path)?,
            flate2::Compression::fast(),
        );
        let mut writer = tar::Builder::new(compress);
        let mut entry = tar::Header::new_gnu();
        entry.set_size(4);
        entry.set_mode(0o644);
        entry.set_cksum();
        writer.append_data(&mut entry, "a/tool.exe", &b"test"[..])?;
        writer.into_inner()?.finish()?;
        extract(&path, &out, "tool.exe")?;
        assert_eq!(fs::read(&out)?, b"test");
        fs::remove_file(out)?;
        fs::remove_file(path)?;
        fs::remove_dir(dir)?;
        Ok(())
    }
}
