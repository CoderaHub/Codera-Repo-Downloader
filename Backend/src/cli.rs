//! Headless entry points use the same network, archival and audit paths as the GUI.
use super::*;

pub async fn run(app: tauri::AppHandle, args: Vec<String>) -> Result<()> {
    ensure!(
        args.len() >= 4,
        "Expected mode, repository and existing absolute output directory"
    );
    let dir = &args[3];
    ensure!(
        Path::new(dir).is_absolute() && Path::new(dir).is_dir(),
        "Choose an existing absolute directory"
    );
    let mode = args[1].as_str();
    if mode == "--backup" || mode == "--backup-owner" {
        ensure!(
            args.len() <= 6,
            "Expected optional reference and newline-separated paths"
        );
        let repos = if mode == "--backup-owner" {
            repository::repositories(&args[2]).await?
        } else {
            vec![repository(&args[2])?]
        };
        for repo in repos {
            repository::backup_repo(
                &repo,
                dir,
                args.get(4).map_or("", String::as_str),
                args.get(5).map_or("", String::as_str),
                true,
                true,
            )
            .await?;
        }
        return Ok(());
    }
    let mut format = "zip";
    let mut take = if mode == "--archive-all" {
        usize::MAX
    } else {
        1
    };
    let mut tag = None;
    let mut pre = mode == "--archive-all";
    let mut pattern = None;
    let mut incremental = false;
    let mut source = mode == "--archive-source";
    let mut eco = false;
    for arg in &args[4..] {
        match arg.as_str() {
            "--pre" => pre = true,
            "--skip-existing" => incremental = true,
            "--source" => source = true,
            "--eco" => eco = true,
            x if x.starts_with("--format=") => {
                format = &x[9..];
                ensure!(
                    matches!(format, "none" | "zip" | "7z" | "tar.gz" | "tar.xz"),
                    "Invalid format"
                )
            }
            x if x.starts_with("--last=") => {
                take = x[7..].parse()?;
                ensure!(take > 0, "Invalid count")
            }
            x if x.starts_with("--tag=") => {
                tag = Some(&x[6..]);
                pre = true
            }
            x if x.starts_with("--pattern=") => {
                pattern = Some(
                    regex::RegexBuilder::new(&x[10..])
                        .case_insensitive(true)
                        .build()?,
                )
            }
            _ => bail!("Unsupported option"),
        }
    }
    let project = inspect(&args[2], dir).await?;
    let history = history(app.clone()).map_err(anyhow::Error::msg)?;
    let batch = uuid::Uuid::new_v4().to_string();
    let mut matched = false;
    for mut r in project
        .releases
        .into_iter()
        .filter(|r| (pre || !r.pre) && tag.is_none_or(|t| r.tag == t))
        .take(take)
    {
        for a in &mut r.files {
            a.selected = if a.source {
                source || r.tag == "no-published-release"
            } else {
                mode != "--archive-source" && pattern.as_ref().is_none_or(|p| p.is_match(&a.name))
            };
        }
        if !r.files.iter().any(|a| a.selected) {
            continue;
        }
        matched = true;
        if incremental
            && history.iter().any(|row| {
                row["state"] == "done"
                    && row["job"]["repo"] == project.repo
                    && row["job"]["dir"] == *dir
                    && row["job"]["engine"] == format
                    && row["job"]["r"] == json!(r)
                    && maintenance::verify_row(row).is_ok()
            })
        {
            continue;
        }
        let id = uuid::Uuid::new_v4().to_string();
        let job = Job {
            hub: None,
            project_name: String::new(),
            eco,
            html: true,
            id: id.clone(),
            batch: batch.clone(),
            dir: dir.clone(),
            repo: project.repo.clone(),
            home: project.home.clone(),
            branch: project.branch.clone(),
            name: if r.tag == format::SNAPSHOT_TAG {
                format!("{} - Source", project.repo.rsplit('/').next().unwrap())
            } else {
                format!("{}-{}", project.repo.rsplit('/').next().unwrap(), r.tag)
            },
            r,
            engine: format.into(),
            speed: 0,
            parallel: 3,
            lanes: 4,
            flat: false,
            docs: true,
            links: true,
            ar: false,
        };
        process(&app, &job).await?;
        audit(app.clone(), id).await.map_err(anyhow::Error::msg)?;
    }
    ensure!(matched, "No matching release files");
    Ok(())
}
