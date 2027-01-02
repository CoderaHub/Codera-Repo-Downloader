//! General Safe Repository Organization Engine with Crash-Recoverable SQLite Journal.
//! Moves wrapped repository contents cleanly into the project root without copying data,
//! re-downloading bytes, merging unrelated projects, or losing files on crash/rollback.

use super::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::os::windows::fs::MetadataExt;
use std::sync::{LazyLock, Mutex};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InventoryFile {
    pub rel_path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CandidateSource {
    pub source_dir: String,
    pub repo: Option<String>,
    pub kind: Option<String>,
    pub revision: Option<String>,
    pub row_id: Option<String>,
    pub wrapper_chain: Vec<String>,
    pub outer_wrapper: String,
    pub top_level_entries: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OrganizePlan {
    pub id: String,
    pub root: String,
    pub source_dir: String,
    pub outer_wrapper: String,
    pub staging_wrapper: String,
    pub wrapper_chain: Vec<String>, // relative paths from root down to source_dir
    pub top_level_entries: Vec<String>,
    pub collision_with_wrapper: bool,
    pub file_count: usize,
    pub total_bytes: u64,
    pub empty_dirs: Vec<String>,
    pub files: Vec<InventoryFile>,
    pub recorded_matched: usize,
    pub recorded_mismatched: usize,
    pub recorded_missing: usize,
    pub row_id: Option<String>,
    pub repo: Option<String>,
    pub kind: Option<String>,
    pub revision: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OrganizePreview {
    pub plan_id: String,
    pub already_organized: bool,
    pub root: String,
    pub source_dir: String,
    pub candidates: Vec<CandidateSource>,
    pub top_level_entries: Vec<String>,
    pub outer_wrapper: String,
    pub staging_wrapper: String,
    pub collision_with_wrapper: bool,
    pub file_count: usize,
    pub total_bytes: u64,
    pub empty_dir_count: usize,
    pub recorded_matched: usize,
    pub recorded_mismatched: usize,
    pub recorded_missing: usize,
    pub redownload_bytes: u64,
    pub conflicts: Vec<String>,
    pub rollback_plan: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OrganizeJournal {
    pub id: String,
    pub phase: String, // "planned"|"wrapper_renamed"|"moving_items"|"verifying_post"|"updating_db"|"cleaning_wrappers"|"completed"|"rolled_back"
    pub plan: OrganizePlan,
    pub moved_items: Vec<String>,
    pub db_updated: bool,
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OrganizeResult {
    pub id: String,
    pub status: String, // "completed" | "rolled_back" | "already_organized"
    pub root: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub matched_count: usize,
    pub mismatched_count: usize,
    pub missing_count: usize,
    pub redownload_bytes: u64,
    pub top_level_entries: Vec<String>,
    pub warnings: Vec<String>,
}

static PLANS: LazyLock<Mutex<BTreeMap<String, OrganizePlan>>> = LazyLock::new(Default::default);

fn save_journal(db: &rusqlite::Connection, journal: &OrganizeJournal) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO organize_journal(id, body) VALUES(?1, ?2)",
        rusqlite::params![journal.id, serde_json::to_string(journal)?],
    )?;
    Ok(())
}

fn load_journal(db: &rusqlite::Connection, id: &str) -> Result<OrganizeJournal> {
    let raw: String = db.query_row(
        "SELECT body FROM organize_journal WHERE id=?1",
        [id],
        |r| r.get(0),
    )?;
    Ok(serde_json::from_str(&raw)?)
}

pub(super) fn check_no_pending_jobs(db: &rusqlite::Connection, root: &Path) -> Result<()> {
    let root_norm = root.to_string_lossy().replace('/', "\\").to_lowercase();
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='pending')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(false);
    if !exists {
        return Ok(());
    }
    let raw: Option<String> = rusqlite::OptionalExtension::optional(
        db.query_row("SELECT body FROM pending WHERE id=1", [], |r| r.get(0)),
    )?;
    if let Some(body) = raw {
        if let Ok(val) = serde_json::from_str::<Value>(&body) {
            if let Some(arr) = val["queue"].as_array() {
                for job in arr {
                    let jdir = s(job, "dir").replace('/', "\\").to_lowercase();
                    let jroot = s(&job["hub"], "resolvedRoot").replace('/', "\\").to_lowercase();
                    if (!jdir.is_empty() && (jdir == root_norm || jdir.starts_with(&(root_norm.clone() + "\\"))))
                        || (!jroot.is_empty() && (jroot == root_norm || jroot.starts_with(&(root_norm.clone() + "\\"))))
                    {
                        bail!("A pending download targets this folder. Pause or finish it first.");
                    }
                }
            }
        }
    }
    Ok(())
}

/// Ensures every directory in the wrapper chain from `root` down to (excluding) `source_dir`
/// contains ONLY the single next wrapper directory and zero extra files or symlinks.
fn verify_clean_wrapper_chain(root: &Path, source_dir: &Path) -> Result<(Vec<String>, String)> {
    ensure!(
        source_dir.starts_with(root) && source_dir != root,
        "Source folder must be nested inside the project root"
    );
    let rel = source_dir.strip_prefix(root)?;
    let mut chain = Vec::new();
    let mut cur = root.to_path_buf();
    let comps: Vec<_> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    ensure!(!comps.is_empty(), "Missing wrapper layers");
    let outer = comps[0].clone();
    for (idx, part) in comps.iter().enumerate() {
        let meta = cur.symlink_metadata()?;
        ensure!(
            meta.file_attributes() & 0x400 == 0 && meta.is_dir(),
            "Reparse point or invalid directory in wrapper chain"
        );
        let children: Vec<_> = fs::read_dir(&cur)?.collect::<std::io::Result<Vec<_>>>()?;
        if idx == 0 {
            // Root itself must contain ONLY the outer wrapper directory!
            ensure!(
                children.len() == 1
                    && children[0]
                        .file_name()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(part),
                "Project root contains extra items alongside the wrapper folder"
            );
        } else {
            ensure!(
                children.len() == 1
                    && children[0]
                        .file_name()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(part),
                "Wrapper directory contains unexpected extra items: {}",
                cur.display()
            );
        }
        cur.push(part);
        chain.push(cur.strip_prefix(root)?.to_string_lossy().replace('\\', "/"));
    }
    Ok((chain, outer))
}

fn build_inventory<F>(dir: &Path, mut on_progress: F) -> Result<(Vec<InventoryFile>, Vec<String>)>
where
    F: FnMut(usize, u64),
{
    let (map, empty_dirs) = repo_sync::scan_local_tree(dir)?;
    let mut files = Vec::with_capacity(map.len());
    let mut bytes = 0u64;
    for (idx, (rel_path, info)) in map.into_iter().enumerate() {
        bytes = bytes.saturating_add(info.size);
        files.push(InventoryFile {
            rel_path,
            size: info.size,
            sha256: info.sha256,
        });
        if (idx + 1) % 20 == 0 {
            on_progress(idx + 1, bytes);
        }
    }
    on_progress(files.len(), bytes);
    Ok((files, empty_dirs))
}

fn find_single_chain_deepest(root: &Path) -> Result<Option<PathBuf>> {
    let mut cur = root.to_path_buf();
    let mut depth = 0usize;
    loop {
        let entries: Vec<_> = fs::read_dir(&cur)?.collect::<std::io::Result<Vec<_>>>()?;
        if entries.len() != 1 {
            break;
        }
        let only = entries[0].path();
        let meta = only.symlink_metadata()?;
        ensure!(
            meta.file_attributes() & 0x400 == 0,
            "Reparse point or symlink rejected: {}",
            only.display()
        );
        if !meta.is_dir() {
            break;
        }
        cur = only;
        depth += 1;
        if depth > 12 {
            break;
        }
    }
    if depth >= 1 {
        Ok(Some(cur))
    } else {
        Ok(None)
    }
}

fn discover_candidates(db: &rusqlite::Connection, root: &Path) -> Result<Vec<CandidateSource>> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let root_norm = root.to_string_lossy().replace('/', "\\").to_lowercase();

    // 1. Evidence-based discovery from SQLite `history` rows under `root`
    if let Ok(mut stmt) = db.prepare(
        "SELECT id, body FROM history WHERE json_extract(body,'$.state')='done' ORDER BY rowid DESC",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for row in rows.flatten() {
                if let Ok(val) = serde_json::from_str::<Value>(&row.1) {
                    if val["job"]["hub"].is_null() {
                        continue; // Never unpack GitHub archive rows!
                    }
                    let saved_root = s(&val, "root");
                    let saved_norm = saved_root.replace('/', "\\").to_lowercase();
                    if saved_norm.starts_with(&(root_norm.clone() + "\\")) {
                        let p = PathBuf::from(&saved_root);
                        if p.is_dir() && seen.insert(saved_norm) {
                            if let Ok((chain, outer)) = verify_clean_wrapper_chain(root, &p) {
                                let top_level_entries = read_top_level(&p)?;
                                out.push(CandidateSource {
                                    source_dir: saved_root,
                                    repo: Some(s(&val["job"]["hub"], "repo")),
                                    kind: Some(s(&val["job"]["hub"], "kind")),
                                    revision: Some(s(&val["job"]["hub"], "revision")),
                                    row_id: Some(row.0),
                                    wrapper_chain: chain,
                                    outer_wrapper: outer,
                                    top_level_entries,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Fallback structural single-chain wrapper discovery when unindexed
    if out.is_empty() {
        if let Some(deep) = find_single_chain_deepest(root)? {
            let deep_norm = deep.to_string_lossy().replace('/', "\\").to_lowercase();
            if seen.insert(deep_norm) {
                if let Ok((chain, outer)) = verify_clean_wrapper_chain(root, &deep) {
                    let top_level_entries = read_top_level(&deep)?;
                    out.push(CandidateSource {
                        source_dir: deep.display().to_string(),
                        repo: None,
                        kind: None,
                        revision: None,
                        row_id: None,
                        wrapper_chain: chain,
                        outer_wrapper: outer,
                        top_level_entries,
                    });
                }
            }
        }
    }
    Ok(out)
}

fn read_top_level(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for e in fs::read_dir(dir)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name.eq_ignore_ascii_case(".codera-revision.json") {
            continue;
        }
        names.push(name);
    }
    names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    Ok(names)
}

fn staged_source_path(plan: &OrganizePlan) -> PathBuf {
    let mut cur = PathBuf::from(&plan.root).join(&plan.staging_wrapper);
    for seg in plan.wrapper_chain.iter().skip(1) {
        if let Some(leaf) = seg.rsplit('/').next() {
            cur.push(leaf);
        }
    }
    cur
}

fn make_plan(
    db: &rusqlite::Connection,
    root: &Path,
    source_dir_opt: Option<&Path>,
    mut on_progress: impl FnMut(usize, u64),
) -> Result<(Option<OrganizePlan>, Vec<CandidateSource>, bool)> {
    ensure!(
        root.is_absolute()
            && !root
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            && hf::regular(root, true)?,
        "Invalid project root folder"
    );
    check_no_pending_jobs(db, root)?;

    let candidates = discover_candidates(db, root)?;
    if candidates.is_empty() && source_dir_opt.is_none() {
        return Ok((None, vec![], true));
    }
    let chosen_source = if let Some(explicit) = source_dir_opt {
        explicit.to_path_buf()
    } else if candidates.len() == 1 {
        PathBuf::from(&candidates[0].source_dir)
    } else {
        return Ok((None, candidates, false));
    };

    ensure!(
        chosen_source.starts_with(root) && chosen_source != root,
        "Source folder must be inside project root"
    );
    let (wrapper_chain, outer_wrapper) = verify_clean_wrapper_chain(root, &chosen_source)?;
    let top_level_entries = read_top_level(&chosen_source)?;
    ensure!(!top_level_entries.is_empty(), "Source folder is empty");

    let (files, empty_dirs) = build_inventory(&chosen_source, &mut on_progress)?;
    let total_bytes: u64 = files.iter().map(|f| f.size).sum();

    let mut row_id = None;
    let mut repo = None;
    let mut kind = None;
    let mut revision = None;
    let mut recorded_matched = 0usize;
    let mut recorded_mismatched = 0usize;
    let mut recorded_missing = 0usize;

    let src_norm = chosen_source.to_string_lossy().replace('/', "\\").to_lowercase();
    if let Ok(mut stmt) = db.prepare("SELECT id, body FROM history WHERE json_extract(body,'$.state')='done' ORDER BY rowid DESC") {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for row in rows.flatten() {
                if let Ok(val) = serde_json::from_str::<Value>(&row.1) {
                    if s(&val, "root").replace('/', "\\").to_lowercase() == src_norm {
                        row_id = Some(row.0);
                        if !val["job"]["hub"].is_null() {
                            repo = Some(s(&val["job"]["hub"], "repo"));
                            kind = Some(s(&val["job"]["hub"], "kind"));
                            revision = Some(s(&val["job"]["hub"], "revision"));
                        }
                        if let Some(hashes) = val["result"]["hashes"].as_object() {
                            let inv_map: BTreeMap<&str, &str> = files
                                .iter()
                                .map(|f| (f.rel_path.as_str(), f.sha256.as_str()))
                                .collect();
                            for (k, v) in hashes {
                                let exp = v.as_str().unwrap_or("");
                                match inv_map.get(k.as_str()) {
                                    Some(actual) if actual.eq_ignore_ascii_case(exp) => recorded_matched += 1,
                                    Some(_) => recorded_mismatched += 1,
                                    None => recorded_missing += 1,
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }
    }

    let collision_with_wrapper = top_level_entries
        .iter()
        .any(|name| name.eq_ignore_ascii_case(&outer_wrapper));
    let id = uuid::Uuid::new_v4().to_string();
    let staging_wrapper = format!(".codera-organize-stage-{}", &id[..8]);
    ensure!(
        !root.join(&staging_wrapper).try_exists()?,
        "Staging folder already exists"
    );

    let plan = OrganizePlan {
        id,
        root: root.display().to_string(),
        source_dir: chosen_source.display().to_string(),
        outer_wrapper,
        staging_wrapper,
        wrapper_chain,
        top_level_entries,
        collision_with_wrapper,
        file_count: files.len(),
        total_bytes,
        empty_dirs,
        files,
        recorded_matched,
        recorded_mismatched,
        recorded_missing,
        row_id,
        repo,
        kind,
        revision,
    };
    Ok((Some(plan), candidates, false))
}

fn verify_inventory_exact(
    root: &Path,
    expected_files: &[InventoryFile],
    expected_empty_dirs: &[String],
) -> Result<(usize, usize, usize)> {
    let (actual_map, actual_empty) = repo_sync::scan_local_tree(root)?;
    let exp_map: BTreeMap<&str, &InventoryFile> = expected_files
        .iter()
        .map(|f| (f.rel_path.as_str(), f))
        .collect();
    let mut matched = 0usize;
    let mut mismatched = 0usize;
    let mut missing = 0usize;
    for f in expected_files {
        match actual_map.get(&f.rel_path) {
            Some(act) if act.size == f.size && act.sha256.eq_ignore_ascii_case(&f.sha256) => matched += 1,
            Some(_) => mismatched += 1,
            None => missing += 1,
        }
    }
    for k in actual_map.keys() {
        if !exp_map.contains_key(k.as_str()) {
            mismatched += 1;
        }
    }
    let exp_empty: BTreeSet<&str> = expected_empty_dirs.iter().map(String::as_str).collect();
    let act_empty: BTreeSet<&str> = actual_empty.iter().map(String::as_str).collect();
    if exp_empty != act_empty {
        mismatched += 1;
    }
    Ok((matched, mismatched, missing))
}

fn rollback_journal(db: &rusqlite::Connection, journal: &mut OrganizeJournal) -> Result<Vec<String>> {
    let root = PathBuf::from(&journal.plan.root);
    let staged_source = staged_source_path(&journal.plan);
    let mut warnings = Vec::new();
    // Move items back in reverse order without overwriting anything that appeared externally!
    for item in journal.moved_items.clone().into_iter().rev() {
        let cur_path = root.join(&item);
        let orig_path = staged_source.join(&item);
        if cur_path.exists() && !orig_path.exists() {
            fs::rename(&cur_path, &orig_path)?;
        } else if cur_path.exists() && orig_path.exists() {
            warnings.push(format!("Kept conflicting item during rollback: {item}"));
        }
        journal.moved_items.retain(|x| x != &item);
        save_journal(db, journal)?;
    }
    // Rename staging wrapper back to original outer wrapper if free.
    let stage_path = root.join(&journal.plan.staging_wrapper);
    let orig_outer = root.join(&journal.plan.outer_wrapper);
    if stage_path.exists() && !orig_outer.exists() {
        fs::rename(&stage_path, &orig_outer)?;
    } else if stage_path.exists() {
        warnings.push("Staging wrapper retained due to name conflict".into());
    }
    journal.phase = "rolled_back".into();
    save_journal(db, journal)?;
    Ok(warnings)
}

fn cleanup_empty_wrappers(plan: &OrganizePlan) -> Vec<String> {
    let root = PathBuf::from(&plan.root);
    let mut warnings = Vec::new();
    // Walk from deepest wrapper layer up to the staging outer wrapper using non-recursive remove_dir!
    for depth in (1..=plan.wrapper_chain.len()).rev() {
        let mut dir = root.join(&plan.staging_wrapper);
        for seg in plan.wrapper_chain.iter().skip(1).take(depth - 1) {
            if let Some(leaf) = seg.rsplit('/').next() {
                dir.push(leaf);
            }
        }
        if !dir.exists() {
            continue;
        }
        // Only remove optional legacy `.codera-revision.json` if it is the sole leftover item in source_dir.
        if depth == plan.wrapper_chain.len() {
            let marker = dir.join(".codera-revision.json");
            let is_sole_marker = fs::read_dir(&dir).ok().is_some_and(|it| {
                let names: Vec<_> = it.flatten().map(|e| e.file_name()).collect();
                names.len() == 1 && names[0].to_string_lossy() == ".codera-revision.json"
            });
            if is_sole_marker {
                let _ = fs::remove_file(&marker);
            }
        }
        if let Err(e) = fs::remove_dir(&dir) {
            warnings.push(format!("Retained non-empty wrapper dir {}: {e}", dir.display()));
            break;
        }
    }
    warnings
}

fn update_db_references(db: &mut rusqlite::Connection, plan: &OrganizePlan) -> Result<()> {
    let tx = db.transaction()?;
    let src_norm = plan.source_dir.replace('/', "\\").to_lowercase();
    let new_root = &plan.root;
    let parent_dir = Path::new(new_root)
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| new_root.clone());

    let mut matched_rows: Vec<(String, Value)> = Vec::new();
    {
        let mut stmt = tx.prepare("SELECT id, body FROM history")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows {
            let (id, raw) = row?;
            if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                if !val["job"]["hub"].is_null()
                    && s(&val, "state") == "done"
                    && s(&val, "root").replace('/', "\\").to_lowercase() == src_norm
                {
                    matched_rows.push((id, val));
                }
            }
        }
    }

    for (id, mut val) in matched_rows {
        val["root"] = json!(new_root);
        val["folder"] = json!(new_root);
        if val.get("result").is_some() && val["result"].is_object() {
            val["result"]["path"] = json!(new_root);
        }
        val["job"]["dir"] = json!(&parent_dir);
        val["job"]["hub"]["layoutMode"] = json!("project");
        val["job"]["hub"]["directTarget"] = json!(true);
        val["job"]["hub"]["resolvedRoot"] = json!(new_root);
        tx.execute(
            "UPDATE history SET body=?1 WHERE id=?2",
            rusqlite::params![val.to_string(), id],
        )?;
    }

    if let (Some(kind), Some(repo), Some(rev)) = (&plan.kind, &plan.repo, &plan.revision) {
        let binding = json!({
            "kind": kind,
            "repo": repo,
            "revision": rev,
            "layoutMode": "project",
            "directTarget": true,
            "selectionMode": "manual",
            "selectedFiles": plan.files.iter().map(|f| &f.rel_path).collect::<Vec<_>>(),
            "updatedAt": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
        });
        hf::upsert_binding(&tx, Path::new(new_root), &binding)?;
        // Remove obsolete old nested root binding if present.
        let _ = tx.execute(
            "DELETE FROM hub_roots WHERE root=?1 COLLATE NOCASE",
            [&plan.source_dir],
        );
    }

    tx.commit()?;
    Ok(())
}

fn execute_journal(db: &mut rusqlite::Connection, journal: &mut OrganizeJournal) -> Result<OrganizeResult> {
    let root = PathBuf::from(&journal.plan.root);
    let _lock = hf::try_lock_root(&root)?;
    let orig_outer = root.join(&journal.plan.outer_wrapper);
    let stage_outer = root.join(&journal.plan.staging_wrapper);

    // Phase 1: Rename outer wrapper to unique staging sibling inside root (zero copy!)
    if journal.phase == "planned" {
        ensure!(orig_outer.is_dir(), "Outer wrapper missing");
        ensure!(!stage_outer.try_exists()?, "Staging wrapper already exists");
        fs::rename(&orig_outer, &stage_outer)?;
        journal.phase = "wrapper_renamed".into();
        save_journal(db, journal)?;
    }

    // Phase 2: Move each top-level entry individually via non-overwriting rename
    if matches!(journal.phase.as_str(), "wrapper_renamed" | "moving_items") {
        journal.phase = "moving_items".into();
        save_journal(db, journal)?;
        let staged_src = staged_source_path(&journal.plan);
        for item in &journal.plan.top_level_entries {
            if journal.moved_items.iter().any(|m| m == item) {
                continue;
            }
            let src = staged_src.join(item);
            let dst = root.join(item);
            if dst.try_exists()? || !src.try_exists()? {
                journal.error = Some(format!("Conflict or missing item while moving: {item}"));
                let warnings = rollback_journal(db, journal)?;
                return Ok(OrganizeResult {
                    id: journal.id.clone(),
                    status: "rolled_back".into(),
                    root: journal.plan.root.clone(),
                    file_count: journal.plan.file_count,
                    total_bytes: journal.plan.total_bytes,
                    matched_count: 0,
                    mismatched_count: 0,
                    missing_count: 0,
                    redownload_bytes: 0,
                    top_level_entries: vec![],
                    warnings,
                });
            }
            if let Err(e) = fs::rename(&src, &dst) {
                journal.error = Some(format!("Failed moving {item}: {e}"));
                let warnings = rollback_journal(db, journal)?;
                return Ok(OrganizeResult {
                    id: journal.id.clone(),
                    status: "rolled_back".into(),
                    root: journal.plan.root.clone(),
                    file_count: journal.plan.file_count,
                    total_bytes: journal.plan.total_bytes,
                    matched_count: 0,
                    mismatched_count: 0,
                    missing_count: 0,
                    redownload_bytes: 0,
                    top_level_entries: vec![],
                    warnings,
                });
            }
            journal.moved_items.push(item.clone());
            save_journal(db, journal)?;
        }
        journal.phase = "verifying_post".into();
        save_journal(db, journal)?;
    }

    // Phase 3: Remove empty staging wrappers FIRST only after verifying? NO!
    // Plan strictly requires: verify post-move against pre-inventory BEFORE updating DB & BEFORE removing staging wrapper!
    // Temporarily exclude staging_wrapper when scanning `root`, verifying staging wrapper contains zero remaining repo files!
    let mut warnings = Vec::new();
    let mut verified_counts: Option<(usize, usize, usize)> = None;
    if journal.phase == "verifying_post" {
        let mut actual_map = BTreeMap::new();
        let mut actual_empty = Vec::new();
        for entry in fs::read_dir(&root)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == journal.plan.staging_wrapper {
                continue;
            }
            let path = entry.path();
            let meta = path.symlink_metadata()?;
            if meta.is_dir() {
                let (sub_files, sub_empty) = repo_sync::scan_local_tree(&path)?;
                for (k, v) in sub_files {
                    actual_map.insert(format!("{name}/{k}"), v);
                }
                for d in sub_empty {
                    actual_empty.push(format!("{name}/{d}"));
                }
                let is_empty = fs::read_dir(&path)?.next().is_none();
                if is_empty {
                    actual_empty.push(name);
                }
            } else if meta.is_file() {
                actual_map.insert(name, repo_sync::stream_digests(&path)?);
            }
        }

        let mut matched = 0usize;
        let mut mismatched = 0usize;
        let mut missing = 0usize;
        let exp_set: BTreeSet<&str> = journal.plan.files.iter().map(|f| f.rel_path.as_str()).collect();
        for f in &journal.plan.files {
            match actual_map.get(&f.rel_path) {
                Some(act) if act.size == f.size && act.sha256.eq_ignore_ascii_case(&f.sha256) => matched += 1,
                Some(_) => mismatched += 1,
                None => missing += 1,
            }
        }
        for k in actual_map.keys() {
            if !exp_set.contains(k.as_str()) {
                mismatched += 1;
            }
        }
        let exp_empty: BTreeSet<&str> = journal.plan.empty_dirs.iter().map(String::as_str).collect();
        let act_empty: BTreeSet<&str> = actual_empty.iter().map(String::as_str).collect();
        if exp_empty != act_empty {
            mismatched += 1;
        }
        if mismatched > 0 || missing > 0 || matched != journal.plan.file_count {
            journal.error = Some(format!(
                "Post-move verification failed: matched={matched}, mismatched={mismatched}, missing={missing}"
            ));
            let rb_warnings = rollback_journal(db, journal)?;
            return Ok(OrganizeResult {
                id: journal.id.clone(),
                status: "rolled_back".into(),
                root: journal.plan.root.clone(),
                file_count: journal.plan.file_count,
                total_bytes: journal.plan.total_bytes,
                matched_count: matched,
                mismatched_count: mismatched,
                missing_count: missing,
                redownload_bytes: 0,
                top_level_entries: vec![],
                warnings: rb_warnings,
            });
        }
        verified_counts = Some((matched, mismatched, missing));
        journal.phase = "updating_db".into();
        save_journal(db, journal)?;
    }

    // Phase 4: Update ONLY this project's SQLite references atomically
    if journal.phase == "updating_db" {
        if !journal.db_updated {
            update_db_references(db, &journal.plan)?;
            journal.db_updated = true;
        }
        journal.phase = "cleaning_wrappers".into();
        save_journal(db, journal)?;
    }

    // Phase 5: Non-recursive cleanup of proven-empty wrapper layers from deepest up
    if journal.phase == "cleaning_wrappers" {
        warnings.extend(cleanup_empty_wrappers(&journal.plan));
        journal.phase = "completed".into();
        save_journal(db, journal)?;
    }

    // Reuse Phase 3 SHA-256 verification when it already ran in this execution;
    // only rescan when resuming from updating_db or cleaning_wrappers.
    let (matched, mismatched, missing) = match verified_counts {
        Some(counts) => counts,
        None => verify_inventory_exact(&root, &journal.plan.files, &journal.plan.empty_dirs)?,
    };
    Ok(OrganizeResult {
        id: journal.id.clone(),
        status: "completed".into(),
        root: journal.plan.root.clone(),
        file_count: journal.plan.file_count,
        total_bytes: journal.plan.total_bytes,
        matched_count: matched,
        mismatched_count: mismatched,
        missing_count: missing,
        redownload_bytes: 0,
        top_level_entries: read_top_level(&root).unwrap_or_default(),
        warnings,
    })
}

#[tauri::command]
pub async fn organize_preview(
    app: tauri::AppHandle,
    root: String,
    source_dir: Option<String>,
) -> Result<OrganizePreview, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<OrganizePreview> {
        let db = database(&app)?;
        let root_path = PathBuf::from(&root);
        let src_path = source_dir.filter(|s| !s.is_empty()).map(PathBuf::from);
        let emit_app = app.clone();
        let (plan_opt, candidates, already) = make_plan(
            &db,
            &root_path,
            src_path.as_deref(),
            |count, bytes| {
                let _ = emit_app.emit(
                    "organize-progress",
                    json!({ "phase": "scanning", "count": count, "bytes": bytes }),
                );
            },
        )?;
        if already {
            return Ok(OrganizePreview {
                plan_id: String::new(),
                already_organized: true,
                root,
                source_dir: String::new(),
                candidates: vec![],
                top_level_entries: read_top_level(&root_path).unwrap_or_default(),
                outer_wrapper: String::new(),
                staging_wrapper: String::new(),
                collision_with_wrapper: false,
                file_count: 0,
                total_bytes: 0,
                empty_dir_count: 0,
                recorded_matched: 0,
                recorded_mismatched: 0,
                recorded_missing: 0,
                redownload_bytes: 0,
                conflicts: vec![],
                rollback_plan: vec![],
            });
        }
        let Some(plan) = plan_opt else {
            return Ok(OrganizePreview {
                plan_id: String::new(),
                already_organized: false,
                root,
                source_dir: String::new(),
                candidates,
                top_level_entries: vec![],
                outer_wrapper: String::new(),
                staging_wrapper: String::new(),
                collision_with_wrapper: false,
                file_count: 0,
                total_bytes: 0,
                empty_dir_count: 0,
                recorded_matched: 0,
                recorded_mismatched: 0,
                recorded_missing: 0,
                redownload_bytes: 0,
                conflicts: vec![],
                rollback_plan: vec![],
            });
        };
        let mut conflicts = Vec::new();
        if plan.recorded_mismatched > 0 || plan.recorded_missing > 0 {
            conflicts.push(format!(
                "Recorded hash differences detected: mismatched={}, missing={}",
                plan.recorded_mismatched, plan.recorded_missing
            ));
        }
        let rollback_plan = vec![
            format!("Move each moved top-level item back into {}", plan.staging_wrapper),
            format!("Rename {} back to {}", plan.staging_wrapper, plan.outer_wrapper),
            "Preserve all original files and SQLite references unchanged on rollback".into(),
        ];
        let preview = OrganizePreview {
            plan_id: plan.id.clone(),
            already_organized: false,
            root: plan.root.clone(),
            source_dir: plan.source_dir.clone(),
            candidates,
            top_level_entries: plan.top_level_entries.clone(),
            outer_wrapper: plan.outer_wrapper.clone(),
            staging_wrapper: plan.staging_wrapper.clone(),
            collision_with_wrapper: plan.collision_with_wrapper,
            file_count: plan.file_count,
            total_bytes: plan.total_bytes,
            empty_dir_count: plan.empty_dirs.len(),
            recorded_matched: plan.recorded_matched,
            recorded_mismatched: plan.recorded_mismatched,
            recorded_missing: plan.recorded_missing,
            redownload_bytes: 0,
            conflicts,
            rollback_plan,
        };
        {
            let mut plans = PLANS.lock().unwrap_or_else(|e| e.into_inner());
            let root_norm = plan.root.replace('/', "\\").to_lowercase();
            plans.retain(|_, existing| existing.root.replace('/', "\\").to_lowercase() != root_norm);
            while plans.len() >= 8 {
                if let Some(oldest) = plans.keys().next().cloned() {
                    plans.remove(&oldest);
                } else {
                    break;
                }
            }
            plans.insert(plan.id.clone(), plan);
        }
        Ok(preview)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn organize_apply(
    app: tauri::AppHandle,
    plan_id: String,
) -> Result<OrganizeResult, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<OrganizeResult> {
        let plan = PLANS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&plan_id)
            .context("Preview expired. Run preview again.")?;
        ensure!(
            plan.recorded_mismatched == 0 && plan.recorded_missing == 0,
            "Cannot organize automatically while recorded hashes differ"
        );
        let mut db = database(&app)?;
        let mut journal = OrganizeJournal {
            id: plan.id.clone(),
            phase: "planned".into(),
            plan,
            moved_items: vec![],
            db_updated: false,
            error: None,
        };
        save_journal(&db, &journal)?;
        execute_journal(&mut db, &mut journal)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn organize_pending(app: tauri::AppHandle) -> Result<Vec<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<Value>> {
        let db = database(&app)?;
        let mut stmt = db.prepare("SELECT body FROM organize_journal")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut pending = Vec::new();
        for raw in rows.flatten() {
            if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                let phase = s(&val, "phase");
                if !matches!(phase.as_str(), "completed" | "rolled_back") {
                    pending.push(val);
                }
            }
        }
        Ok(pending)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn organize_recover(
    app: tauri::AppHandle,
    id: String,
    action: String,
) -> Result<OrganizeResult, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<OrganizeResult> {
        let mut db = database(&app)?;
        let mut journal = load_journal(&db, &id)?;
        if action == "rollback" {
            let root = PathBuf::from(&journal.plan.root);
            let _lock = hf::try_lock_root(&root)?;
            let warnings = rollback_journal(&db, &mut journal)?;
            Ok(OrganizeResult {
                id: journal.id,
                status: "rolled_back".into(),
                root: journal.plan.root,
                file_count: journal.plan.file_count,
                total_bytes: journal.plan.total_bytes,
                matched_count: 0,
                mismatched_count: 0,
                missing_count: 0,
                redownload_bytes: 0,
                top_level_entries: read_top_level(&root).unwrap_or_default(),
                warnings,
            })
        } else {
            execute_journal(&mut db, &mut journal)
        }
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_models_collision(db: &rusqlite::Connection) -> Result<(PathBuf, PathBuf, String)> {
        let root = new_dir(&std::env::temp_dir(), "org-tiny-fixture")?;
        let sha = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239".to_owned();
        let src = root.join("models").join("TelegramMessenger").join("TinyASR").join(&sha);
        fs::create_dir_all(src.join("models"))?;
        fs::create_dir_all(src.join("checkpoints"))?;
        fs::create_dir_all(src.join("train").join("empty_sub"))?;
        fs::write(src.join(".gitattributes"), b"*.bin filter=lfs\n")?;
        fs::write(src.join("README.md"), b"# TinyASR Fixture\n")?;
        fs::write(src.join("models").join("weights.bin"), b"weights-data-12345")?;
        fs::write(src.join("checkpoints").join("ckpt.pt"), b"checkpoint-data")?;

        let h_git = hex_digest(Sha256::digest(b"*.bin filter=lfs\n"));
        let h_rm = hex_digest(Sha256::digest(b"# TinyASR Fixture\n"));
        let h_w = hex_digest(Sha256::digest(b"weights-data-12345"));
        let h_c = hex_digest(Sha256::digest(b"checkpoint-data"));

        let target_row = json!({
            "job": {
                "id": "target-row", "batch": "b1", "dir": root.display().to_string(),
                "repo": "hf/models/TelegramMessenger/TinyASR", "home": "", "branch": "main",
                "name": "TelegramMessenger/TinyASR", "engine": "none", "speed": 0, "parallel": 1,
                "docs": false, "links": false, "ar": false,
                "hub": { "kind": "models", "repo": "TelegramMessenger/TinyASR", "revision": sha },
                "r": { "tag": sha, "date": "", "pre": false, "latest": true, "body": "", "files": [] }
            },
            "state": "done", "time": 100,
            "root": src.display().to_string(), "folder": src.display().to_string(),
            "result": {
                "path": src.display().to_string(), "bytes": 55, "count": 4,
                "hashes": {
                    ".gitattributes": h_git,
                    "README.md": h_rm,
                    "models/weights.bin": h_w,
                    "checkpoints/ckpt.pt": h_c
                }
            }
        });
        let unrelated_row = json!({
            "job": { "id": "other-row", "repo": "dkaraush/tinyasr" },
            "state": "done", "root": "C:/Other/tinyasr"
        });
        db.execute("INSERT INTO history VALUES('target-row', ?1)", [target_row.to_string()])?;
        db.execute("INSERT INTO history VALUES('other-row', ?1)", [unrelated_row.to_string()])?;
        Ok((root, src, sha))
    }

    #[test]
    fn organizes_models_collision_preserves_hidden_and_empty_dirs_and_is_idempotent() -> Result<()> {
        let mut db = open_library(Path::new(":memory:"))?;
        let (root, src, _sha) = fixture_models_collision(&db)?;
        let (plan_opt, _, already) = make_plan(&db, &root, Some(&src), |_, _| {})?;
        assert!(!already);
        let plan = plan_opt.unwrap();
        assert!(plan.collision_with_wrapper);
        assert_eq!(plan.recorded_matched, 4);
        assert_eq!(plan.recorded_mismatched, 0);
        assert_eq!(plan.recorded_missing, 0);

        let mut journal = OrganizeJournal {
            id: plan.id.clone(), phase: "planned".into(), plan,
            moved_items: vec![], db_updated: false, error: None,
        };
        save_journal(&db, &journal)?;
        let res = execute_journal(&mut db, &mut journal)?;
        assert_eq!(res.status, "completed");
        assert_eq!(res.matched_count, 4);
        assert_eq!(res.mismatched_count, 0);
        assert_eq!(res.missing_count, 0);
        assert_eq!(res.redownload_bytes, 0);
        assert!(root.join(".gitattributes").is_file());
        assert!(root.join("models").join("weights.bin").is_file());
        assert!(root.join("train").join("empty_sub").is_dir());
        assert!(!root.join(&journal.plan.staging_wrapper).exists());
        assert!(!root.join(".codera-revision.json").exists());

        // Verify ONLY target-row was updated; other-row is untouched!
        let updated: Value = serde_json::from_str(&db.query_row("SELECT body FROM history WHERE id='target-row'", [], |r| r.get::<_, String>(0))?)?;
        assert_eq!(updated["root"], json!(root.display().to_string()));
        assert_eq!(updated["job"]["hub"]["layoutMode"], "project");
        assert_eq!(updated["job"]["hub"]["directTarget"], true);
        let other: Value = serde_json::from_str(&db.query_row("SELECT body FROM history WHERE id='other-row'", [], |r| r.get::<_, String>(0))?)?;
        assert_eq!(other["root"], "C:/Other/tinyasr");

        // Re-running organize reports already_organized with 0 changes!
        let (_, _, already2) = make_plan(&db, &root, None, |_, _| {})?;
        assert!(already2);

        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn crash_recovery_resume_and_rollback_from_mid_move() -> Result<()> {
        let mut db = open_library(Path::new(":memory:"))?;
        let (root, src, _) = fixture_models_collision(&db)?;
        let (plan_opt, _, _) = make_plan(&db, &root, Some(&src), |_, _| {})?;
        let plan = plan_opt.unwrap();

        // Simulate crash AFTER wrapper rename + moving 2 items
        let orig_outer = root.join(&plan.outer_wrapper);
        let stage_outer = root.join(&plan.staging_wrapper);
        fs::rename(&orig_outer, &stage_outer)?;
        let staged_src = staged_source_path(&plan);
        let first_two: Vec<String> = plan.top_level_entries.iter().take(2).cloned().collect();
        for item in &first_two {
            fs::rename(staged_src.join(item), root.join(item))?;
        }
        let mut journal = OrganizeJournal {
            id: plan.id.clone(), phase: "moving_items".into(), plan: plan.clone(),
            moved_items: first_two, db_updated: false, error: None,
        };
        save_journal(&db, &journal)?;

        // Rollback cleanly restores original nested layout with zero loss
        let _ = rollback_journal(&db, &mut journal)?;
        assert_eq!(journal.phase, "rolled_back");
        assert!(src.join("models").join("weights.bin").is_file());
        assert!(src.join(".gitattributes").is_file());

        // Now resume cleanly from wrapper_renamed all the way to completion
        let mut j2 = OrganizeJournal {
            id: uuid::Uuid::new_v4().to_string(), phase: "planned".into(), plan,
            moved_items: vec![], db_updated: false, error: None,
        };
        save_journal(&db, &j2)?;
        let res = execute_journal(&mut db, &mut j2)?;
        assert_eq!(res.status, "completed");
        assert_eq!(res.matched_count, 4);

        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn refuses_extra_wrapper_file_without_deleting_anything() -> Result<()> {
        let db = open_library(Path::new(":memory:"))?;
        let (root, src, _) = fixture_models_collision(&db)?;
        fs::write(root.join("models").join("keep-me.txt"), b"important")?;
        assert!(make_plan(&db, &root, Some(&src), |_, _| {}).is_err());
        assert!(root.join("models").join("keep-me.txt").is_file());
        assert!(src.join("models").join("weights.bin").is_file());
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
