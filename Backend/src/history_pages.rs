use super::*;
use rusqlite::{Connection, OptionalExtension};

fn page(db: &Connection, before: Option<i64>) -> Result<Value> {
    let mut query =
        db.prepare("SELECT rowid,body FROM history WHERE rowid<?1 ORDER BY rowid DESC LIMIT 256")?;
    let mut cursor = query.query([before.unwrap_or(i64::MAX)])?;
    let mut rows = Vec::<Value>::new();
    let mut next = None;
    let mut bytes = 0;
    while let Some(row) = cursor.next()? {
        let body = row.get_ref(1)?.as_str()?;
        bytes += body.len();
        rows.push(serde_json::from_str(body)?);
        if bytes >= 1024 * 1024 || rows.len() == 256 {
            next = Some(row.get::<_, i64>(0)?.to_string());
            break;
        }
    }
    Ok(json!({"rows":rows,"next":next}))
}

#[tauri::command]
pub async fn history_page(app: tauri::AppHandle, before: Option<String>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Value> {
        page(&database(&app)?, before.map(|v| v.parse()).transpose()?)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

fn status_row(db: &Connection, id: &str) -> Result<Option<Value>> {
    Ok(db.query_row("SELECT json_extract(body,'$.state'),json_extract(body,'$.error') FROM history WHERE id=?1",
        [id],|row|Ok(json!({"state":row.get::<_,Option<String>>(0)?,"error":row.get::<_,Option<String>>(1)?}))).optional()?)
}

#[tauri::command]
pub async fn job_status(app: tauri::AppHandle, id: String) -> Result<Option<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || status_row(&database(&app)?, &id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}
#[test]
fn large_history_order_and_status() -> Result<()> {
    let db = open_library(Path::new(":memory:"))?;
    db.execute_batch("WITH RECURSIVE seq(n) AS (VALUES(1) UNION ALL SELECT n+1 FROM seq WHERE n<50000)
        INSERT INTO history(id,body) SELECT CAST(n AS TEXT),json_object('n',n,'state','done') FROM seq")?;
    let mut next = None;
    let mut n = 50000;
    loop {
        let part = page(&db, next)?;
        for row in part["rows"].as_array().unwrap() {
            assert_eq!(row["n"], n);
            n -= 1;
        }
        next = part["next"].as_str().map(str::parse).transpose()?;
        if next.is_none() {
            break;
        }
    }
    assert_eq!(n, 0);
    assert_eq!(status_row(&db, "25000")?.unwrap()["state"], "done");
    assert!(status_row(&db, "missing")?.is_none());
    Ok(())
}
