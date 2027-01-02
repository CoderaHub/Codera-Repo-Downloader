use super::*;

pub(super) async fn download_release(
    app: &tauri::AppHandle,
    j: &Job,
    root: &Path,
    folder: &Path,
    row: &mut Value,
    tracker: &std::sync::Arc<metrics::JobTracker>,
) -> Result<Value> {
    if let Some(saved) = row.get("packing") {
        let checkpoint: packing::Checkpoint = serde_json::from_value(saved.clone())?;
        app.emit("phase", json!({"id":j.id,"phase":"packing"}))?;
        let _proc = tracker.begin_processing();
        return checkpoint.run(app, j, folder, true).await;
    }
    let r = &j.r;
    let repo = repository(&j.repo)?;
    let url = format!("https://github.com/{repo}");
    let c = client()?;
    let mut names = std::collections::HashSet::new();
    ensure!(j.parallel<=24, "Choose 1–24 downloads or all");
    ensure!(
        matches!(
            j.engine.as_str(),
            "zip" | "none" | "7zip" | "winrar" | "7z" | "tar.gz" | "tar.xz"
        ),
        "Unknown engine"
    );
    let selected: Vec<_> = r.files.iter().filter(|a| a.selected).collect();
    ensure!(!selected.is_empty(), "No files selected");
    for a in &selected {
        ensure!(safe(&a.name) == a.name, "Invalid filename")
    }
    let total: u64 = selected
        .iter()
        .map(|a| {
            a.size.saturating_sub(
                folder
                    .join(&a.name)
                    .metadata()
                    .or_else(|_| folder.join(format!(".{}.partial", a.name)).metadata())
                    .map(|v| v.len())
                    .unwrap_or_default(),
            )
        })
        .sum();
    let archive_bytes: u64 = selected.iter().map(|a| a.size).sum();
    ensure!(
        fs2::available_space(&folder)?
            >= total.saturating_add(archive_bytes.saturating_mul(match j.engine.as_str() {
                "none" if !j.flat => 0,
                "winrar" => 2,
                _ => 1,
            })),
        "Insufficient space"
    );
    for a in &selected {
        ensure!(
            safe(&a.name) == a.name
                && names.insert(a.name.to_lowercase())
                && !a.name.to_lowercase().ends_with(".partial"),
            "Invalid or duplicate filename: {}",
            a.name
        )
    }
    if j.html {
        ensure!(!names.contains("release.html"), "Release.html conflict")
    }
    if j.docs {
        for doc in [
            "manifest.json".to_owned(), "release.crdb".into(),
            "checksums.sha256".into(),
            format!("release-{}.md", safe(format::display_tag(&r.tag)).to_lowercase()),
        ] {
            ensure!(!names.contains(&doc), "Document name conflict: {doc}")
        }
    }
    if j.links {
        ensure!(
            !names.contains("release-page.url"),
            "Shortcut name conflict"
        )
    }
    let mut map = std::collections::BTreeMap::new();
    let mut bytes = 0u64;
    let mut checks = String::new();
    let snapshot = r.tag == "no-published-release";
    let page = if snapshot {
        url.clone()
    } else {
        format!("{url}/releases/tag/{}", segment(&r.tag))
    };
    let sha = if r.direct || !j.docs {
        "Unavailable".into()
    } else if snapshot {
        r.files[0].url.split('/').last().unwrap().into()
    } else if accounts::skip_optional_request() {
        "Unavailable".into()
    } else {
        tokio::time::timeout(
            Duration::from_secs(6),
            api(&c, &format!("{repo}/commits/{}", segment(&r.tag))),
        )
        .await
        .ok()
        .and_then(Result::ok)
        .map(|v| s(&v, "sha"))
        .unwrap_or_else(|| "Unavailable".into())
    };
    ready(app, &j.id).await?;
    let kind = if r.direct {
        "Direct asset"
    } else if snapshot {
        "Snapshot"
    } else if r.pre {
        "Pre-release"
    } else {
        "Stable"
    };
    let mut report = format!(
        "# {repo} · {}\n\n[{kind}]({page}) · {} · {sha}\n\n",
        format::display_tag(&r.tag), r.date
    );
    if !root.join("Official-Website.url").exists() && j.links {
        report.push_str(if j.ar {
            "لم يتوفر موقع رسمي في بيانات المستودع.\n\n"
        } else {
            "Official website not available in repository metadata.\n\n"
        })
    }
    report.push_str(if j.ar {
        "## الملفات ونتائج التحقق\n\n| الملف | الحجم بالبايت | البصمة | التحقق |\n"
    } else {
        "## Files and verification\n\n| File | Bytes | SHA-256 | Verification |\n"
    });
    report.push_str("|:---:|:---:|:---:|:---:|\n");
    let width = fair::width(j.parallel,selected.len());
    let lanes = (j.lanes.clamp(1, 6) / width).max(1);
    let limit = if j.speed == 0 {
        0
    } else {
        j.speed.saturating_mul(1024) / width as u64
    };
    let mut tasks = tokio::task::JoinSet::new();
    let mut pending = selected.iter();
    let mut errors = Vec::new();
    let mut verified = std::collections::BTreeMap::new();
    loop {
        while tasks.len() < width {
            if status(app, &j.id) == "cancel" {
                // Wait for any other writers and blocking verifiers before removal.
                break;
            }
            let Some(a) = pending.next() else { break };
            let (app, c, j, a, path, tr) = (
                app.clone(),
                c.clone(),
                j.clone(),
                (*a).clone(),
                folder.join(&a.name),
                tracker.clone(),
            );
            tasks.spawn(accounts::SESSION.scope(accounts::identity()?, async move{let d=fetch(&app,&c,&j,&a,&path,lanes,limit,Some(tr)).await.map_err(|e|{
 crate::fair::progress(&app,json!({"id":j.id,"file":a.name,"state":"failed","rate":0,"wait":0,"size":a.size,"done":0}));e})?;Ok::<_,anyhow::Error>((a,d,path.metadata()?.len()))}));
        }
        let Some(x) = tasks.join_next().await else {
            break;
        };
        let (a, d, n) = match x? {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{e:#}"));
                continue;
            }
        };
        bytes += n;
        row["written"][&a.name] = json!(d);
        verified.insert(a.name.clone(), (a, d, n));
    }
    ensure!(status(app, &j.id) != "cancel", "Cancelled");
    ensure!(errors.is_empty(), "{}", errors.join(" · "));
    for (_, (a, d, n)) in verified {
        let proof = if a.source {
            "Generated source · local hash"
        } else if a.digest.is_empty() {
            "Size · local hash"
        } else {
            "GitHub SHA-256"
        };
        report += &format!("| {} | {n} | {d} | {proof} |\n", a.name);
        checks += &format!("{d}  {}\n", a.name);
        map.insert(a.name, d);
    }
    ready(app, &j.id).await?;
    if j.html {
        generated(
            folder,
            "Release.html",
            &repository::release_html(&repo, r),
            &mut map,
        )?;
    }
    if j.docs {
        report += if j.ar {
            "\n## الملفات المستبعدة\n"
        } else {
            "\n## Excluded files\n"
        };
        for a in r.files.iter().filter(|a| !a.selected) {
            report += &format!("- {} · selection\n", a.name)
        }
        let platforms = [
            "windows",
            "linux",
            "macos",
            "android",
            "darwin",
            "x64",
            "x86",
            "amd64",
            "arm64",
            "aarch64",
            "universal",
        ];
        let visible = platforms
            .into_iter()
            .filter(|p| r.files.iter().any(|a| a.name.to_lowercase().contains(p)))
            .collect::<Vec<_>>();
        report += &format!(
            "\n## Platform markers in filenames\n\n{}\n",
            visible.join(", ")
        );
        let changes: Vec<_> = r
            .body
            .lines()
            .filter(|l| l.starts_with("- ") || l.starts_with("* "))
            .collect();
        let people = regex::Regex::new(r"@[A-Za-z0-9-]+")?
            .find_iter(&r.body)
            .map(|m| m.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        report += &format!(
            "\n## Summary\n\n{} list items · Mentions: {}\n\n{}\n\n## Official notes\n\n{}",
            changes.len(),
            people.into_iter().collect::<Vec<_>>().join(", "),
            changes.join("\n\n"),
            r.body
        );
        if let Some(link) = r
            .body
            .split_whitespace()
            .find(|v| v.starts_with(&format!("{url}/compare/")))
        {
            report += &format!(
                "\n\n[Compare]({})\n",
                link.trim_end_matches([')', ']', '>'])
            )
        }
        generated(
            &folder,
            &format!("RELEASE-{}.md", safe(format::display_tag(&r.tag))),
            &report,
            &mut map,
        )?;
        let legacy=j.flat || j.engine!="none" || r.direct || snapshot;
        if legacy {generated(&folder, "Checksums.sha256", &checks, &mut map)?;}
        let mut info = serde_json::to_value(j)?;
        info["dir"] = json!("");
        info["pattern"] = Value::Null;
        let manifest = serde_json::to_string_pretty(
            &json!({"repository":repo,"job":info,"sha":sha,"hashes":map,"bytes":bytes,"count":selected.len()}),
        )?;
        if !r.direct && !snapshot {
            let digest=crdb::release(folder,&repo,&r.tag,&manifest)?;
            map.insert("Release.crdb".into(),digest);
        }
        if legacy {
            let mut value:Value=serde_json::from_str(&manifest)?;
            value["hashes"]=json!(map);
            generated(folder,"Manifest.json",&serde_json::to_string_pretty(&value)?,&mut map)?;
        }
    }
    if j.links && !snapshot {
        generated(
            &folder,
            "Release-Page.url",
            &format!("[InternetShortcut]\r\nURL={page}\r\n"),
            &mut map,
        )?
    }
    row["written"] = json!(map);
    ready(app, &j.id).await?;
    app.emit("phase", json!({"id":j.id,"phase":"packing"}))?;
    let _proc = tracker.begin_processing();
    let flat = j.flat;
    if flat || j.engine != "none" {
        // Source snapshots can have no declared size until the download completes.
        let needed = bytes.saturating_mul(if j.engine == "winrar" { 2 } else { 1 });
        ensure!(fs2::available_space(folder)? >= needed, "Insufficient space");
    }
    if flat && j.engine == "none" {
        let dir = folder.to_path_buf();
        let hashes = tokio::task::spawn_blocking(move || flat::publish(&dir, &map)).await??;
        return Ok(
            json!({"path":folder.parent(),"flat":true,"hashes":hashes,"bytes":bytes,"count":selected.len(),"kind":kind}),
        );
    }
    if j.engine == "none" {
        return Ok(json!({"path":folder,"hashes":map,"bytes":bytes,"count":selected.len(),"kind":kind}));
    }
    let checkpoint = packing::Checkpoint::new(map, bytes, selected.len(), kind);
    checkpoint.check_new(folder, &j.engine)?;
    row["packing"] = serde_json::to_value(&checkpoint)?;
    row["summary"] = json!(tracker.finalize("active"));
    save(app, &j.id, row)?;
    checkpoint.run(app, j, folder, false).await
}
