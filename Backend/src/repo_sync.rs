//! Smart Repository Update, Read-only Verify, Pinned Repair, and Manual Folder Link.
//! Never modifies files during Verify or Diff, never claims ownership of manual files,
//! never mixes two revisions, and backs up user-approved modified files before overwrite.

use super::*;
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LocalFileInfo {
    pub size: u64,
    pub sha256: String,
    pub git_blob: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RemoteFileInfo {
    pub name: String,
    pub size: u64,
    pub digest: String, // "sha256:..." or "git:..."
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiffEntry {
    pub name: String,
    pub category: String, // matched|remote_new|local_missing|corrupted|remote_changed|local_modified|conflict|local_extra|remote_deleted|unverifiable
    pub local_size: Option<u64>,
    pub remote_size: Option<u64>,
    pub local_digest: Option<String>,
    pub remote_digest: Option<String>,
    pub default_selected: bool,
    pub actionable: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VerifyReport {
    pub root: String,
    pub mode: String, // "local" | "online"
    pub total_expected: usize,
    pub publisher_verified: usize,
    pub local_verified: usize,
    pub missing: usize,
    pub corrupted: usize,
    pub unverifiable: usize,
    pub extra: usize,
    pub limit_note: String,
    pub entries: Vec<DiffEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiffReport {
    pub root: String,
    pub repo: String,
    pub kind: String,
    pub branch: String,
    pub base_revision: Option<String>,
    pub target_revision: String,
    pub selection_mode: String,
    pub needs_policy_choice: bool,
    pub repair_only: bool,
    pub transfer_bytes: u64,
    pub reusable_bytes: u64,
    pub free_space: u64,
    pub extra_space_needed: u64,
    pub actionable_count: usize,
    pub counts: BTreeMap<String, usize>,
    pub warnings: Vec<String>,
    pub entries: Vec<DiffEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LinkResult {
    pub root: String,
    pub repo: String,
    pub kind: String,
    pub revision: String,
    pub matched_count: usize,
    pub total_local_files: usize,
    pub total_bytes: u64,
}

pub(crate) fn stream_digests(path: &Path) -> Result<LocalFileInfo> {
    let meta = path.symlink_metadata()?;
    ensure!(
        !meta.file_type().is_symlink() && meta.is_file(),
        "Refusing to hash non-regular file: {}",
        path.display()
    );
    let size = meta.len();
    let mut sha = Sha256::new();
    let mut git = Sha1::new();
    git.update(format!("blob {size}\0"));
    let mut f = fs::File::open(path)?;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
        git.update(&buf[..n]);
    }
    Ok(LocalFileInfo {
        size,
        sha256: hex_digest(sha.finalize()),
        git_blob: hex_digest(git.finalize()),
    })
}

pub(crate) fn matches_digest(local: &LocalFileInfo, digest: &str) -> Option<bool> {
    if let Some(hex_sha) = digest.strip_prefix("sha256:") {
        Some(local.sha256.eq_ignore_ascii_case(hex_sha))
    } else if let Some(hex_git) = digest.strip_prefix("git:") {
        Some(local.git_blob.eq_ignore_ascii_case(hex_git))
    } else if digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(local.sha256.eq_ignore_ascii_case(digest))
    } else {
        // Unknown or missing digest algorithm: never mark as corrupted.
        None
    }
}

fn pattern_matches(text: &str, patterns: &str) -> bool {
    patterns
        .split([',', ';', '\n'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .any(|p| {
            if !p.contains(['*', '?']) {
                return text.to_lowercase().contains(&p.to_lowercase());
            }
            let mut re = String::from("^");
            for ch in p.chars() {
                match ch {
                    '*' => re.push_str(".*"),
                    '?' => re.push('.'),
                    c => re.push_str(&regex::escape(&c.to_string())),
                }
            }
            re.push('$');
            regex::RegexBuilder::new(&re)
                .case_insensitive(true)
                .build()
                .is_ok_and(|rx| rx.is_match(text))
        })
}

pub(crate) fn scan_local_tree(root: &Path) -> Result<(BTreeMap<String, LocalFileInfo>, Vec<String>)> {
    let mut files = BTreeMap::new();
    let mut empty_dirs = Vec::new();
    fn walk(
        base: &Path,
        cur: &Path,
        files: &mut BTreeMap<String, LocalFileInfo>,
        empty_dirs: &mut Vec<String>,
    ) -> Result<()> {
        let mut has_any = false;
        for entry in fs::read_dir(cur)? {
            let entry = entry?;
            let path = entry.path();
            let meta = path.symlink_metadata()?;
            use std::os::windows::fs::MetadataExt;
            ensure!(
                meta.file_attributes() & 0x400 == 0,
                "Reparse point or symlink rejected: {}",
                path.display()
            );
            has_any = true;
            let rel = path
                .strip_prefix(base)
                .context("Path escaped root")?
                .to_string_lossy()
                .replace('\\', "/");
            if meta.is_dir() {
                walk(base, &path, files, empty_dirs)?;
            } else if meta.is_file() {
                if rel.eq_ignore_ascii_case(".codera-revision.json") {
                    continue;
                }
                files.insert(rel, stream_digests(&path)?);
            }
        }
        if !has_any && cur != base {
            let rel = cur
                .strip_prefix(base)
                .context("Dir escaped root")?
                .to_string_lossy()
                .replace('\\', "/");
            empty_dirs.push(rel);
        }
        Ok(())
    }
    ensure!(hf::regular(root, true)?, "Missing or unsafe repository folder");
    walk(root, root, &mut files, &mut empty_dirs)?;
    empty_dirs.sort();
    Ok((files, empty_dirs))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_diff(
    root_str: &str,
    repo: &str,
    kind: &str,
    branch: &str,
    base_revision: Option<String>,
    target_revision: &str,
    baseline_hashes: &BTreeMap<String, String>,
    baseline_selected: &BTreeSet<String>,
    local_files: &BTreeMap<String, LocalFileInfo>,
    remote_files: &[RemoteFileInfo],
    selection_mode: &str,
    include: &str,
    exclude: &str,
    repair_only: bool,
    needs_policy_choice: bool,
    free_space: u64,
) -> DiffReport {
    let remote_map: BTreeMap<&str, &RemoteFileInfo> = remote_files
        .iter()
        .map(|f| (f.name.as_str(), f))
        .collect();
    let mut all_names: BTreeSet<String> = BTreeSet::new();
    for k in local_files.keys() {
        all_names.insert(k.clone());
    }
    for f in remote_files {
        all_names.insert(f.name.clone());
    }
    for k in baseline_hashes.keys() {
        all_names.insert(k.clone());
    }

    let mut entries = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut transfer_bytes = 0u64;
    let mut reusable_bytes = 0u64;
    let mut actionable_count = 0usize;
    let mut warnings = Vec::new();

    for name in all_names {
        let local = local_files.get(&name);
        let remote = remote_map.get(name.as_str()).copied();
        let base_hex = baseline_hashes.get(&name);
        let was_selected = baseline_selected.contains(&name);

        let category = match (local, remote, base_hex) {
            (Some(loc), Some(rem), base_opt) => {
                let remote_ok = matches_digest(loc, &rem.digest);
                let base_ok = base_opt.map(|h| matches_digest(loc, h)).flatten();
                match (remote_ok, base_ok) {
                    (Some(true), _) => "matched",
                    (None, Some(true)) => "unverifiable",
                    (None, _) => "unverifiable",
                    (Some(false), Some(true)) => "remote_changed",
                    (Some(false), Some(false)) => {
                        if repair_only || base_revision.as_deref() == Some(target_revision) {
                            "corrupted"
                        } else {
                            "conflict"
                        }
                    }
                    (Some(false), None) => {
                        if repair_only {
                            "corrupted"
                        } else {
                            "local_modified"
                        }
                    }
                }
            }
            (None, Some(_rem), base_opt) => {
                if base_opt.is_some() || was_selected {
                    "local_missing"
                } else {
                    "remote_new"
                }
            }
            (Some(_loc), None, base_opt) => {
                if base_opt.is_some() {
                    "remote_deleted"
                } else {
                    "local_extra"
                }
            }
            (None, None, Some(_)) => continue,
            (None, None, None) => continue,
        };

        let in_rules = (include.trim().is_empty() || pattern_matches(&name, include))
            && (exclude.trim().is_empty() || !pattern_matches(&name, exclude));

        let default_selected = match category {
            "local_missing" | "corrupted" => {
                if repair_only {
                    was_selected || base_hex.is_some()
                } else if selection_mode == "all" {
                    true
                } else if selection_mode == "rules" {
                    in_rules
                } else {
                    was_selected || base_hex.is_some()
                }
            }
            "remote_new" => {
                if repair_only || needs_policy_choice {
                    false
                } else if selection_mode == "all" {
                    true
                } else if selection_mode == "rules" {
                    in_rules
                } else {
                    false
                }
            }
            "remote_changed" => {
                if repair_only {
                    false
                } else if selection_mode == "all" {
                    true
                } else if selection_mode == "rules" {
                    in_rules
                } else {
                    was_selected || base_hex.is_some()
                }
            }
            // Never auto-select modified/conflict/extra/deleted/unverifiable files!
            _ => false,
        };

        let actionable = matches!(
            category,
            "remote_new" | "local_missing" | "corrupted" | "remote_changed" | "local_modified" | "conflict"
        );
        if default_selected {
            transfer_bytes = transfer_bytes.saturating_add(remote.map_or(0, |r| r.size));
            actionable_count += 1;
        }
        if category == "matched" {
            reusable_bytes = reusable_bytes.saturating_add(local.map_or(0, |l| l.size));
        }
        *counts.entry(category.to_owned()).or_insert(0) += 1;

        entries.push(DiffEntry {
            name,
            category: category.to_owned(),
            local_size: local.map(|l| l.size),
            remote_size: remote.map(|r| r.size),
            local_digest: local.map(|l| format!("sha256:{}", l.sha256)),
            remote_digest: remote.map(|r| r.digest.clone()),
            default_selected,
            actionable,
        });
    }

    if needs_policy_choice {
        warnings.push("Previous selection intent was not recorded. Choose All, Rules, or Manual before expanding.".into());
    }
    let extra_space_needed = transfer_bytes.saturating_sub(free_space);
    DiffReport {
        root: root_str.to_owned(),
        repo: repo.to_owned(),
        kind: kind.to_owned(),
        branch: branch.to_owned(),
        base_revision,
        target_revision: target_revision.to_owned(),
        selection_mode: selection_mode.to_owned(),
        needs_policy_choice,
        repair_only,
        transfer_bytes,
        reusable_bytes,
        free_space,
        extra_space_needed,
        actionable_count,
        counts,
        warnings,
        entries,
    }
}

#[tauri::command]
pub async fn open_folder(path: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    if !target.is_absolute() || !hf::regular(&target, true).map_err(|e| e.to_string())? {
        return Err("Folder does not exist or is not accessible".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let system_root = std::env::var_os("SystemRoot").ok_or("Missing SystemRoot")?;
        let explorer = PathBuf::from(system_root).join("explorer.exe");
        std::process::Command::new(explorer)
            .arg(&target)
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn repo_verify(
    app: tauri::AppHandle,
    root: String,
    row_id: Option<String>,
) -> Result<VerifyReport, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<VerifyReport> {
        let dir = PathBuf::from(&root);
        ensure!(dir.is_absolute() && hf::regular(&dir, true)?, "Invalid repository folder");
        let db = database(&app)?;
        let row: Option<Value> = if let Some(id) = row_id {
            let raw: Option<String> = rusqlite::OptionalExtension::optional(
                db.query_row("SELECT body FROM history WHERE id=?1", [id], |r| r.get(0)),
            )?;
            raw.and_then(|s| serde_json::from_str(&s).ok())
        } else {
            let raw: Option<String> = rusqlite::OptionalExtension::optional(db.query_row(
                "SELECT body FROM history WHERE json_extract(body,'$.root')=?1 COLLATE NOCASE AND json_extract(body,'$.state')='done' ORDER BY rowid DESC LIMIT 1",
                [&root],
                |r| r.get(0),
            ))?;
            raw.and_then(|s| serde_json::from_str(&s).ok())
        };
        let mut expected: BTreeMap<String, String> = BTreeMap::new();
        let mut publisher_digests: BTreeMap<String, String> = BTreeMap::new();
        if let Some(r) = &row {
            if let Some(obj) = r["result"]["hashes"].as_object() {
                for (k, v) in obj {
                    if let Some(h) = v.as_str() {
                        expected.insert(k.clone(), h.to_owned());
                    }
                }
            }
            if let Some(arr) = r["job"]["r"]["files"].as_array() {
                for item in arr {
                    let name = s(item, "name");
                    let d = s(item, "digest");
                    if !name.is_empty() && !d.is_empty() {
                        publisher_digests.insert(name, d);
                    }
                }
            }
        }
        let (local_files, _) = scan_local_tree(&dir)?;
        let mut all: BTreeSet<String> = expected.keys().cloned().collect();
        all.extend(local_files.keys().cloned());

        let mut entries = Vec::new();
        let mut publisher_verified = 0;
        let mut local_verified = 0;
        let mut missing = 0;
        let mut corrupted = 0;
        let mut unverifiable = 0;
        let mut extra = 0;

        for name in all {
            match (local_files.get(&name), expected.get(&name)) {
                (Some(loc), Some(exp)) => {
                    let pub_ok = publisher_digests
                        .get(&name)
                        .and_then(|d| matches_digest(loc, d));
                    let exp_ok = matches_digest(loc, exp);
                    let cat = match (pub_ok, exp_ok) {
                        (Some(true), _) => {
                            publisher_verified += 1;
                            "publisher_verified"
                        }
                        (_, Some(true)) => {
                            local_verified += 1;
                            "local_verified"
                        }
                        (Some(false), _) | (_, Some(false)) => {
                            corrupted += 1;
                            "corrupted"
                        }
                        _ => {
                            unverifiable += 1;
                            "unverifiable"
                        }
                    };
                    entries.push(DiffEntry {
                        name,
                        category: cat.into(),
                        local_size: Some(loc.size),
                        remote_size: None,
                        local_digest: Some(format!("sha256:{}", loc.sha256)),
                        remote_digest: Some(exp.clone()),
                        default_selected: false,
                        actionable: cat == "corrupted",
                    });
                }
                (None, Some(exp)) => {
                    missing += 1;
                    entries.push(DiffEntry {
                        name,
                        category: "local_missing".into(),
                        local_size: None,
                        remote_size: None,
                        local_digest: None,
                        remote_digest: Some(exp.clone()),
                        default_selected: false,
                        actionable: true,
                    });
                }
                (Some(loc), None) => {
                    extra += 1;
                    entries.push(DiffEntry {
                        name,
                        category: "local_extra".into(),
                        local_size: Some(loc.size),
                        remote_size: None,
                        local_digest: Some(format!("sha256:{}", loc.sha256)),
                        remote_digest: None,
                        default_selected: false,
                        actionable: false,
                    });
                }
                (None, None) => {}
            }
        }
        let limit_note = if publisher_digests.is_empty() {
            "Offline local verification against recorded hashes. Run Update to compare against live publisher metadata.".into()
        } else {
            "Read-only check comparing local files against recorded publisher and local SHA-256 hashes.".into()
        };
        Ok(VerifyReport {
            root,
            mode: "local".into(),
            total_expected: expected.len(),
            publisher_verified,
            local_verified,
            missing,
            corrupted,
            unverifiable,
            extra,
            limit_note,
            entries,
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn repo_diff(
    app: tauri::AppHandle,
    root: String,
    repo: String,
    kind: String,
    branch: String,
    account: String,
    selection_mode: Option<String>,
    include: Option<String>,
    exclude: Option<String>,
    pinned_revision: Option<String>,
    repair_only: bool,
) -> Result<DiffReport, String> {
    (|| async move {
        let dir = PathBuf::from(&root);
        ensure!(dir.is_absolute() && hf::regular(&dir, true)?, "Invalid repository folder");
        let db = database(&app)?;
        let binding = hf::get_binding(&db, &dir);
        let row: Option<Value> = rusqlite::OptionalExtension::optional(db.query_row(
            "SELECT body FROM history WHERE json_extract(body,'$.root')=?1 COLLATE NOCASE AND json_extract(body,'$.state')='done' ORDER BY rowid DESC LIMIT 1",
            [&root],
            |r| r.get(0),
        ))?
        .and_then(|raw: String| serde_json::from_str(&raw).ok());
        drop(db);

        let mut baseline_hashes = BTreeMap::new();
        let mut baseline_selected = BTreeSet::new();
        let mut base_revision = None;
        let mut saved_mode = String::new();
        let mut saved_include = String::new();
        let mut saved_exclude = String::new();
        if let Some(b) = &binding {
            saved_mode = s(b, "selectionMode");
            saved_include = s(b, "include");
            saved_exclude = s(b, "exclude");
            let rev = s(b, "revision");
            if rev.len() == 40 {
                base_revision = Some(rev);
            }
            if let Some(arr) = b["selectedFiles"].as_array() {
                for v in arr.iter().filter_map(Value::as_str) {
                    baseline_selected.insert(v.to_owned());
                }
            }
        }
        if let Some(r) = &row {
            if base_revision.is_none() {
                let rev = s(&r["job"]["hub"], "revision");
                if rev.len() == 40 {
                    base_revision = Some(rev);
                }
            }
            if saved_mode.is_empty() {
                saved_mode = s(&r["job"]["hub"], "selectionMode");
            }
            if let Some(obj) = r["result"]["hashes"].as_object() {
                for (k, v) in obj {
                    if let Some(h) = v.as_str() {
                        baseline_hashes.insert(k.clone(), h.to_owned());
                    }
                }
            }
            if baseline_selected.is_empty() {
                if let Some(arr) = r["job"]["r"]["files"].as_array() {
                    for f in arr.iter().filter(|f| f["selected"] == true) {
                        let name = s(f, "name");
                        if !name.is_empty() {
                            baseline_selected.insert(name);
                        }
                    }
                }
            }
        }

        let target_ref = if repair_only {
            base_revision
                .clone()
                .or(pinned_revision.clone())
                .unwrap_or_else(|| branch.clone())
        } else {
            pinned_revision
                .clone()
                .filter(|r| !r.is_empty())
                .unwrap_or_else(|| branch.clone())
        };

        hf::validate_params(&kind, &repo, &target_ref, &account)?;

        let c = hf::client_hf_pub()?;
        let key = hf::token_pub(&app, &account)?;
        let data = hf::api_pub(
            &c,
            &format!("{kind}/{repo}/revision/{}?blobs=true", segment(&target_ref)),
            &key,
        )
        .await?;
        let target_revision = s(&data, "sha");
        ensure!(
            target_revision.len() == 40 && target_revision.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid remote revision"
        );
        let mut remote_files = Vec::new();
        for item in data["siblings"].as_array().context("Missing remote file list")? {
            let name = s(item, "rfilename");
            let lfs = s(&item["lfs"], "sha256");
            let git = s(item, "blobId");
            let digest = if lfs.len() == 64 {
                format!("sha256:{lfs}")
            } else if git.len() == 40 {
                format!("git:{git}")
            } else {
                String::new()
            };
            let size = item["size"].as_u64().unwrap_or(0);
            remote_files.push(RemoteFileInfo { name, size, digest });
        }

        let dir_clone = dir.clone();
        let (local_files, _) = tokio::task::spawn_blocking(move || scan_local_tree(&dir_clone)).await??;
        let free_space = fs2::available_space(&dir).unwrap_or(0);

        let needs_policy_choice = selection_mode.is_none() && saved_mode.is_empty() && !repair_only;
        let effective_mode = selection_mode
            .filter(|m| !m.is_empty())
            .or_else(|| (!saved_mode.is_empty()).then_some(saved_mode))
            .unwrap_or_else(|| "manual".into());
        let inc = include.unwrap_or(saved_include);
        let exc = exclude.unwrap_or(saved_exclude);

        Ok(compute_diff(
            &root,
            &repo,
            &kind,
            &branch,
            base_revision,
            &target_revision,
            &baseline_hashes,
            &baseline_selected,
            &local_files,
            &remote_files,
            &effective_mode,
            &inc,
            &exc,
            repair_only,
            needs_policy_choice,
            free_space,
        ))
    })()
    .await
    .map_err(|e: anyhow::Error| e.to_string())
}

#[tauri::command]
pub async fn repo_backup_before_replace(
    app: tauri::AppHandle,
    root: String,
    files: Vec<String>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<String> {
        let base = PathBuf::from(&root);
        ensure!(hf::regular(&base, true)?, "Invalid repository folder");
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        let recovery_dir = app
            .path()
            .app_local_data_dir()?
            .join("Recovery")
            .join(format!("{stamp}-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&recovery_dir)?;
        for rel in files {
            let src = hf::child(&base, &rel, false)?;
            if !hf::regular(&src, false)? {
                continue;
            }
            let dst = hf::child(&recovery_dir, &rel, false)?;
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src, &dst)?;
        }
        Ok(recovery_dir.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn repo_link_folder(
    app: tauri::AppHandle,
    root: String,
    repo: String,
    kind: String,
    branch: String,
    revision: String,
) -> Result<LinkResult, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<LinkResult> {
        let dir = PathBuf::from(&root);
        ensure!(dir.is_absolute() && hf::regular(&dir, true)?, "Invalid folder");
        hf::validate_params(&kind, &repo, &branch, "")?;
        ensure!(
            revision.is_empty()
                || (revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit())),
            "Invalid revision"
        );
        let (local_files, _) = scan_local_tree(&dir)?;
        let total_bytes: u64 = local_files.values().map(|f| f.size).sum();
        let db = database(&app)?;
        // Store binding in hub_roots WITHOUT claiming app ownership (never adds a fake download row).
        let binding = json!({
            "kind": kind,
            "repo": repo,
            "revision": revision,
            "revisionRef": branch,
            "layoutMode": "project",
            "directTarget": true,
            "selectionMode": "manual",
            "manualLink": true,
            "selectedFiles": local_files.keys().cloned().collect::<Vec<_>>(),
            "updatedAt": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
        });
        hf::upsert_binding(&db, &dir, &binding)?;
        Ok(LinkResult {
            root,
            repo,
            kind,
            revision,
            matched_count: local_files.len(),
            total_local_files: local_files.len(),
            total_bytes,
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lf(content: &[u8]) -> LocalFileInfo {
        let mut sha = Sha256::new();
        sha.update(content);
        let mut git = Sha1::new();
        git.update(format!("blob {}\0", content.len()));
        git.update(content);
        LocalFileInfo {
            size: content.len() as u64,
            sha256: hex_digest(sha.finalize()),
            git_blob: hex_digest(git.finalize()),
        }
    }

    #[test]
    fn classifies_all_diff_categories_and_respects_policies() {
        let rev1 = "1".repeat(40);
        let rev2 = "2".repeat(40);
        let ok = lf(b"same");
        let modified = lf(b"local-edit");
        let old_base = lf(b"orig");
        let extra = lf(b"personal");
        let bad_local = lf(b"corrupt");
        let deleted_local = lf(b"gone");

        let mut baseline = BTreeMap::new();
        baseline.insert("same.bin".into(), old_base.sha256.clone());
        baseline.insert("same.bin".into(), ok.sha256.clone());
        baseline.insert("changed_remote.bin".into(), old_base.sha256.clone());
        baseline.insert("conflict.bin".into(), old_base.sha256.clone());
        baseline.insert("deleted_remote.bin".into(), deleted_local.sha256.clone());
        baseline.insert("missing.bin".into(), old_base.sha256.clone());

        let mut local = BTreeMap::new();
        local.insert("same.bin".into(), ok.clone());
        local.insert("changed_remote.bin".into(), old_base.clone());
        local.insert("conflict.bin".into(), modified.clone());
        local.insert("local_mod.bin".into(), modified.clone());
        local.insert("extra.bin".into(), extra.clone());
        local.insert("deleted_remote.bin".into(), deleted_local.clone());
        local.insert("unknown_hash.bin".into(), bad_local.clone());

        let remote = vec![
            RemoteFileInfo { name: "same.bin".into(), size: 4, digest: format!("sha256:{}", ok.sha256) },
            RemoteFileInfo { name: "changed_remote.bin".into(), size: 9, digest: format!("sha256:{}", "a".repeat(64)) },
            RemoteFileInfo { name: "conflict.bin".into(), size: 9, digest: format!("sha256:{}", "b".repeat(64)) },
            RemoteFileInfo { name: "local_mod.bin".into(), size: 9, digest: format!("sha256:{}", "c".repeat(64)) },
            RemoteFileInfo { name: "missing.bin".into(), size: 4, digest: format!("sha256:{}", old_base.sha256) },
            RemoteFileInfo { name: "new_remote.bin".into(), size: 100, digest: format!("sha256:{}", "d".repeat(64)) },
            RemoteFileInfo { name: "unknown_hash.bin".into(), size: 7, digest: String::new() },
        ];

        let selected: BTreeSet<String> = ["same.bin", "missing.bin", "changed_remote.bin"]
            .into_iter().map(String::from).collect();

        // Manual policy: leaves remote_new unchecked and never auto-selects conflict/local_mod/extra/deleted
        let manual = compute_diff(
            "C:/r", "o/r", "models", "main", Some(rev1.clone()), &rev2,
            &baseline, &selected, &local, &remote, "manual", "", "", false, false, 1024 * 1024,
        );
        let cat = |name: &str| manual.entries.iter().find(|e| e.name == name).unwrap();
        assert_eq!(cat("same.bin").category, "matched");
        assert_eq!(cat("changed_remote.bin").category, "remote_changed");
        assert_eq!(cat("conflict.bin").category, "conflict");
        assert!(!cat("conflict.bin").default_selected);
        assert_eq!(cat("local_mod.bin").category, "local_modified");
        assert!(!cat("local_mod.bin").default_selected);
        assert_eq!(cat("missing.bin").category, "local_missing");
        assert!(cat("missing.bin").default_selected);
        assert_eq!(cat("new_remote.bin").category, "remote_new");
        assert!(!cat("new_remote.bin").default_selected);
        assert_eq!(cat("extra.bin").category, "local_extra");
        assert!(!cat("extra.bin").default_selected);
        assert_eq!(cat("deleted_remote.bin").category, "remote_deleted");
        assert!(!cat("deleted_remote.bin").default_selected);
        assert_eq!(cat("unknown_hash.bin").category, "unverifiable");

        // All policy: selects remote_new + missing + changed_remote (still protects conflict/local_mod!)
        let all = compute_diff(
            "C:/r", "o/r", "models", "main", Some(rev1.clone()), &rev2,
            &baseline, &selected, &local, &remote, "all", "", "", false, false, 1024 * 1024,
        );
        assert!(all.entries.iter().find(|e| e.name == "new_remote.bin").unwrap().default_selected);
        assert!(!all.entries.iter().find(|e| e.name == "conflict.bin").unwrap().default_selected);

        // Rules policy: only selects matching pattern
        let rules = compute_diff(
            "C:/r", "o/r", "models", "main", Some(rev1), &rev2,
            &baseline, &selected, &local, &remote, "rules", "new_*.bin", "", false, false, 1024 * 1024,
        );
        assert!(rules.entries.iter().find(|e| e.name == "new_remote.bin").unwrap().default_selected);
        assert!(!rules.entries.iter().find(|e| e.name == "changed_remote.bin").unwrap().default_selected);
    }

    #[test]
    fn zero_byte_noop_when_all_files_match() {
        let rev = "a".repeat(40);
        let ok = lf(b"verified");
        let mut baseline = BTreeMap::new();
        baseline.insert("a.bin".into(), ok.sha256.clone());
        let mut local = BTreeMap::new();
        local.insert("a.bin".into(), ok.clone());
        let remote = vec![RemoteFileInfo { name: "a.bin".into(), size: 8, digest: format!("git:{}", ok.git_blob) }];
        let sel: BTreeSet<String> = ["a.bin".into()].into_iter().collect();
        let diff = compute_diff(
            "C:/r", "o/r", "models", "main", Some(rev.clone()), &rev,
            &baseline, &sel, &local, &remote, "all", "", "", false, false, 1000,
        );
        assert_eq!(diff.transfer_bytes, 0);
        assert_eq!(diff.actionable_count, 0);
    }

    #[test]
    fn rejects_invalid_repo_sync_params() {
        assert!(hf::validate_params("models", "TelegramMessenger/TinyASR", "main", "").is_ok());
        assert!(hf::validate_params("models", "gpt2", "0".repeat(40).as_str(), "user_1").is_ok());
        assert!(hf::validate_params("models/../api", "o/r", "main", "").is_err());
        assert!(hf::validate_params("models", "o/r/extra", "main", "").is_err());
        assert!(hf::validate_params("models", "../secret", "main", "").is_err());
        assert!(hf::validate_params("models", "o/r", "main?foo=bar", "").is_err());
        assert!(hf::validate_params("models", "o/r", "main", "../bad").is_err());
        assert!(hf::validate_params("other", "o/r", "main", "").is_err());
    }
}
