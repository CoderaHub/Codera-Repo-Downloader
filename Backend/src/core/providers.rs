//! The queue, journal, cancellation and history are shared. Authentication,
//! request hosts, file identity and publication are provider-specific.
use super::*;
pub(super) async fn run(app: &tauri::AppHandle, j: &Job) -> Result<Value> {
    match &j.hub {
        Some(_) => hf::run(app, j).await,
        None => process(app, j).await,
    }
}

fn migrate(db: &mut rusqlite::Connection, entries: Vec<Value>) -> Result<usize> {
    use rusqlite::OptionalExtension;
    let tx = db.transaction()?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS pending(id INTEGER PRIMARY KEY,body TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS migrations(name TEXT PRIMARY KEY)",
    )?;
    if tx.execute(
        "INSERT OR IGNORE INTO migrations VALUES('archivist.hub.v1')",
        [],
    )? == 0
    {
        return Ok(0);
    }
    let saved: Option<String> = tx
        .query_row("SELECT body FROM pending WHERE id=1", [], |r| r.get(0))
        .optional()?;
    let mut journal: Value = saved
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or_else(|| json!({"queue":[],"held":[]}));
    if journal["held"].is_null() {
        journal["held"] = json!([])
    }
    let mut count = 0;
    for entry in entries {
        let job: Job = serde_json::from_value(entry["job"].clone())?;
        ensure!(
            job.hub.is_some() && uuid::Uuid::parse_str(&job.id).is_ok(),
            "Invalid legacy download"
        );
        let state = s(&entry, "state");
        ensure!(
            matches!(state.as_str(), "paused" | "done" | "failed" | "cancelled"),
            "Invalid legacy state"
        );
        let path = s(&entry, "path");
        let mut row = json!({"job":job,"legacy":true,"time":entry["time"].as_u64().unwrap_or(0),"root":path,"folder":path,"state":state});
        if state == "done" {
            row["result"] = json!({"path":path,"bytes":entry["bytes"].as_u64().unwrap_or(0),"count":0,"kind":"Hub"});
        }
        if tx.execute(
            "INSERT OR IGNORE INTO history VALUES(?1,?2)",
            [&job.id, &row.to_string()],
        )? == 0
        {
            continue;
        }
        if state == "paused" {
            let queue = journal["queue"]
                .as_array_mut()
                .context("Invalid saved queue")?;
            if !queue.iter().any(|v| v["id"] == job.id) {
                queue.push(json!(job));
                journal["held"]
                    .as_array_mut()
                    .context("Invalid holds")?
                    .push(json!(job.batch));
            }
        }
        count += 1;
    }
    tx.execute(
        "INSERT OR REPLACE INTO pending VALUES(1,?1)",
        [journal.to_string()],
    )?;
    tx.commit()?;
    Ok(count)
}
#[tauri::command]
pub async fn migrate_hub(app: tauri::AppHandle, entries: Vec<Value>) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        database(&app).and_then(|mut db| migrate(&mut db, entries))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[test]
fn migration_rolls_back_and_preserves_existing_tasks() -> Result<()> {
    let mut db = open_library(Path::new(":memory:"))?;
    db.execute_batch(
        r#"CREATE TABLE pending(id INTEGER PRIMARY KEY,body TEXT NOT NULL);
        INSERT INTO pending VALUES(1,'{"queue":[{"id":"keep"}],"held":[],"halted":true}')"#,
    )?;
    let good = json!({"state":"paused","job":{"hub":{"kind":"models","repo":"org/example","revision":"main"},
    "name":"example","id":uuid::Uuid::new_v4().to_string(),"batch":"test","dir":"C:/temp","repo":"hf/models/org/example","home":"","branch":"main",
    "speed":0,"parallel":1,"docs":false,"links":false,"ar":false,"engine":"none",
    "r":{"tag":"main","date":"","body":"","latest":true,"pre":false,"files":[]}}});
    assert!(migrate(&mut db, vec![good.clone(), json!({})]).is_err());
    assert_eq!(migrate(&mut db, vec![good.clone()])?, 1);
    assert_eq!(migrate(&mut db, vec![good])?, 0);
    let saved: String = db.query_row("SELECT body FROM pending WHERE id=1", [], |r| r.get(0))?;
    let data: Value = serde_json::from_str(&saved)?;
    assert_eq!(data["queue"][0]["id"], "keep");
    assert_eq!(data["held"][0], "test");
    assert_eq!(data["halted"], true);
    Ok(())
}
