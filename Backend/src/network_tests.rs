#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    fn mock(replies: Vec<&'static str>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/asset", listener.local_addr().unwrap());
        (
            url,
            std::thread::spawn(move || {
                replies
                    .into_iter()
                    .map(|reply| {
                        let (mut sock, _) = listener.accept().unwrap();
                        let mut b = [0; 4096];
                        let n = sock.read(&mut b).unwrap();
                        write!(sock, "HTTP/1.1 {reply}").unwrap();
                        String::from_utf8_lossy(&b[..n]).to_lowercase()
                    })
                    .collect()
            }),
        )
    }
    const FULL: &str = "200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nabcdef";
    async fn run(replies: Vec<&'static str>, ok: bool) -> Vec<String> {
        let (url, server) = mock(replies);
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let a = Asset {
            name: "a".into(),
            url,
            size: 6,
            digest: format!("sha256:{}", crate::hex_digest(Sha256::digest(b"abcdef"))),
            source: false,
            selected: true,
        };
        let p = dir.join("a");
        let c = Client::builder().no_proxy().build().unwrap();
        let result = tokio::time::timeout(
            Duration::from_secs(10),
            transfer(&c, &a, &p, 1, 0, |_, _, _, _, _| {}, None),
        )
        .await
        .unwrap();
        assert_eq!(result.is_ok(), ok, "{result:?}");
        assert_eq!(p.exists(), ok);
        if ok {
            assert_eq!(fs::read(&p).unwrap(), b"abcdef")
        }
        fs::remove_dir_all(dir).unwrap();
        server.join().unwrap()
    }
    const DROP: &str = "200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nabc";
    #[tokio::test]
    async fn resumes_after_drop() {
        let req = run(
            vec![
                DROP,
                "206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef",
            ],
            true,
        )
        .await;
        assert!(req[1].contains("range: bytes=3-"))
    }
    #[tokio::test]
    async fn resumes_verified_range_without_repeated_etag() {
        let req = run(
            vec![
                "200 OK\r\nContent-Length: 6\r\nETag: \"one\"\r\nConnection: close\r\n\r\nabc",
                "206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef",
            ],
            true,
        )
        .await;
        assert!(req[1].contains("if-range: \"one\""));
        assert!(req[1].contains("range: bytes=3-"));
    }

    #[tokio::test]
    async fn changed_etag_discards_previous_prefix() {
        let req = run(
            vec![
                "200 OK\r\nContent-Length: 6\r\nETag: \"one\"\r\nConnection: close\r\n\r\nabc",
                "206 Partial Content\r\nETag: \"two\"\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef",
                FULL,
            ],
            true,
        )
        .await;
        assert!(!req[2].contains("range:"));
    }

    #[test]
    fn reserves_zip64_headroom_for_deflated_inputs() {
        assert!(needs_zip64(4_294_967_294, false));
        assert!(needs_zip64(4_294_967_296, true));
        assert!(!needs_zip64(1024, false));
    }

    #[tokio::test]
    async fn ignores_range_safely() {
        run(vec![DROP, FULL], true).await;
    }
    #[tokio::test]
    async fn invalid_range() {
        run(
            vec![
                DROP,
                "206 Partial Content\r\nContent-Range: bytes 2-4/6\r\nContent-Length: 3\r\n\r\ndef",
            ],
            false,
        )
        .await;
    }
    #[tokio::test]
    async fn retry_after() {
        run(
            vec![
                "429 Slow\r\nRetry-After: 1\r\nContent-Length: 0\r\n\r\n",
                FULL,
            ],
            true,
        )
        .await;
    }
    #[tokio::test]
    async fn missing() {
        run(vec!["404 Missing\r\nContent-Length: 0\r\n\r\n"], false).await;
    }
    #[tokio::test]
    async fn integrity() {
        run(
            vec!["200 OK\r\nContent-Length: 6\r\n\r\nzzzzzz", FULL],
            true,
        )
        .await;
    }
    #[tokio::test]
    async fn range_expired() {
        run(
            vec![DROP, "416 Range\r\nContent-Length: 0\r\n\r\n", FULL],
            true,
        )
        .await;
    }

    #[tokio::test]
    async fn segmented_roundtrip() -> Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let url = format!("http://{}/test", listener.local_addr()?);
        let server = std::thread::spawn(move || {
            let mut workers = vec![];
            for _ in 0..4 {
                let (mut socket, _) = listener.accept().unwrap();
                workers.push(std::thread::spawn(move||{
 let mut buf=[0;4096];let n=socket.read(&mut buf).unwrap();
 let request=String::from_utf8_lossy(&buf[..n]).to_lowercase();
 let range=request.split("range: bytes=").nth(1).unwrap().lines().next().unwrap();
 let start:u64=range.split('-').next().unwrap().parse().unwrap();
 if start==0{std::thread::sleep(Duration::from_millis(100))}
 write!(socket,"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {range}/{}\r\nContent-Length: {BLOCK}\r\nConnection: close\r\n\r\n",4*BLOCK).unwrap();
 socket.write_all(&vec![(start/BLOCK) as u8;BLOCK as usize]).unwrap();
 }));
            }
            for w in workers {
                w.join().unwrap()
            }
        });
        let mut h = Sha256::new();
        for i in 0..4u8 {
            h.update(vec![i; BLOCK as usize])
        }
        let a = Asset {
            name: "asset".into(),
            url,
            size: BLOCK * 4,
            digest: format!("sha256:{}", crate::hex_digest(h.finalize())),
            source: false,
            selected: true,
        };
        let dir = new_dir(&std::env::temp_dir(), "segment-test")?;
        let path = dir.join("asset");
        tokio::time::timeout(
            Duration::from_secs(15),
            transfer(
                &Client::builder().no_proxy().build()?,
                &a,
                &path,
                4,
                0,
                |_, _, _, _, _| {},
                None,
            ),
        )
        .await??;
        server.join().unwrap();
        fs::remove_file(path)?;
        fs::remove_dir(dir)?;
        Ok(())
    }
    #[tokio::test]
    async fn idle_timeout_and_reconnect() -> Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let url = format!("http://{}/test", listener.local_addr()?);
        let server = std::thread::spawn(move || {
            let (_idle, _) = listener.accept().unwrap();
            let (mut second, _) = listener.accept().unwrap();
            let mut buf = [0; 4096];
            let _ = second.read(&mut buf).unwrap();
            write!(second, "HTTP/1.1 {FULL}").unwrap();
        });
        let a = Asset {
            name: "asset".into(),
            url,
            size: 6,
            digest: String::new(),
            source: false,
            selected: true,
        };
        let dir = new_dir(&std::env::temp_dir(), "stall-test")?;
        let path = dir.join("asset");
        let c = Client::builder()
            .no_proxy()
            .read_timeout(Duration::from_millis(350))
            .build()?;
        tokio::time::timeout(
            Duration::from_secs(8),
            transfer(&c, &a, &path, 1, 0, |_, _, _, _, _| {}, None),
        )
        .await??;
        server.join().unwrap();
        fs::remove_file(path)?;
        fs::remove_dir(dir)?;
        Ok(())
    }

    #[tokio::test]
    async fn github_limit_recovers_without_retrying_permission_denials() -> Result<()> {
        let c = Client::builder().no_proxy().build()?;
        let (url,server)=mock(vec!["403 Forbidden\r\nX-RateLimit-Remaining: 0\r\nRetry-After: 1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n","200 OK\r\nContent-Length: 2\r\n\r\n{}"]);
        assert_eq!(api_request(c.get(url), "fixture").await?, json!({}));
        assert_eq!(server.join().unwrap().len(), 2);
        let (url,server)=mock(vec!["403 Forbidden\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"message\":\"Access denied\"}"]);
        let error = api_request(c.get(url), "fixture")
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("Access denied") && error.contains("403"));
        assert_eq!(server.join().unwrap().len(), 1);
        Ok(())
    }

    // Simulate codeload ignoring Range and returning a complete, chunked ZIP.
    // A local snapshot may be supplied for a full-scale offline replay.
    #[tokio::test]
    async fn chunked_snapshot_replaces_partial_and_counts_each_byte_once() -> Result<()> {
        let root = new_dir(&std::env::temp_dir(), "snapshot-replay")?;
        let sample = match std::env::var_os("ARCHIVIST_TEST_SOURCE_ZIP") {
            Some(path) => PathBuf::from(path),
            None => {
                let path = root.join("input.zip");
                let mut zip = zip::ZipWriter::new(fs::File::create_new(&path)?);
                zip.start_file("models/example.gz", zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored))?;
                zip.write_all(&vec![17u8; 1024 * 1024])?;
                zip.finish()?;
                path
            }
        };
        let (length, expected) = hash(fs::File::open(&sample)?)?;
        let mut input = fs::File::open(sample)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let asset = Asset {
            name: "Source.zip".into(),
            url: format!("http://{}/snapshot", listener.local_addr()?),
            size: 0,
            source: true,
            selected: true,
            digest: String::new(),
        };
        fs::write(root.join(".Source.zip.partial"), b"stale")?;
        let validator = root.join(format!(".{}.validator.partial", hex_digest(Sha256::digest(asset.name.as_bytes()))));
        fs::write(&validator, "\"old\"")?;
        let server = std::thread::spawn(move || -> std::io::Result<String> {
            let (mut socket, _) = listener.accept()?;
            let mut req = [0; 4096];
            let n = socket.read(&mut req)?;
            write!(socket, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n")?;
            let mut buffer = vec![0u8; 128 * 1024];
            loop {
                let count = input.read(&mut buffer)?;
                write!(socket, "{count:x}\r\n")?;
                socket.write_all(&buffer[..count])?;
                socket.write_all(b"\r\n")?;
                if count == 0 { break; }
            }
            Ok(String::from_utf8_lossy(&req[..n]).to_lowercase())
        });
        let output = root.join("Source.zip");
        let client = Client::builder().no_proxy().build()?;
        let mut completed = 0;
        let got = transfer(&client, &asset, &output, 6, 0, |state, n, total, _, _| {
            assert!(n <= length);
            if state == "done" {
                assert_eq!((n, total), (length, length));
                completed += 1;
            }
        }, None).await?;
        assert!(server.join().unwrap()?.contains("range: bytes=5-"));
        assert_eq!((completed, got), (1, expected));
        assert!(!validator.exists() && !root.join(".Source.zip.partial").exists());
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[tokio::test]
    async fn cancel_during_stalled_stream_releases_partial_for_immediate_removal() -> Result<()> {
        let folder = new_dir(&std::env::temp_dir(), "cancel-stream")?;
        let output = folder.join("Source.zip");
        let part = folder.join(".Source.zip.partial");
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let a = Asset {
            name: "Source.zip".into(), size: 0, source: true, selected: true,
            digest: String::new(), url: format!("http://{}/snapshot", listener.local_addr()?),
        };
        let server = std::thread::spawn(move || -> std::io::Result<()> {
            let (mut socket, _) = listener.accept()?;
            let mut request = [0; 4096];
            let _ = socket.read(&mut request)?;
            write!(socket, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nETag: \"v1\"\r\nConnection: close\r\n\r\n4\r\ntest\r\n")?;
            socket.set_read_timeout(Some(Duration::from_secs(5)))?;
            let _ = socket.read(&mut request);
            Ok(())
        });
        let c = Client::builder().no_proxy().build()?;
        let result = tokio::time::timeout(Duration::from_secs(5), controlled(
            &c, &a, &output, 1, 0,
            || if part.metadata().is_ok_and(|m| m.len() == 4) { "cancel".into() } else { String::new() },
            |_, _, _, _, _| {},
            None,
        )).await?;
        assert_eq!(result.unwrap_err().to_string(), "Cancelled");
        assert_eq!(fs::read(&part)?, b"test");
        assert!(!output.exists());
        let row = json!({
            "root":folder.parent().unwrap(), "folder":folder, "state":"cancelled",
            "job":{"name":"snapshot","batch":"group","id":"test","repo":"a/b","home":"","branch":"main",
                "dir":folder.parent().unwrap(),"docs":false,"links":false,"ar":false,"engine":"none",
                "speed":0,"parallel":1,"r":{"pre":false,"latest":false,"body":"","date":"",
                "tag":"no-published-release","files":[a]}}
        });
        removal::delete_output(&row)?;
        assert!(!folder.exists());
        server.join().unwrap()?;
        Ok(())
    }

}
