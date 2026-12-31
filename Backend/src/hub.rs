use std::{path::PathBuf, process::Stdio, sync::Mutex, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    sync::oneshot,
};

static ACTIVE: Mutex<Option<(String, oneshot::Sender<()>)>> = Mutex::new(None);

struct Running;
impl Drop for Running {
    fn drop(&mut self) {
        *ACTIVE.lock().unwrap() = None;
    }
}

#[tauri::command]
pub async fn hub_transfer(
    request: serde_json::Value,
    progress: tauri::ipc::Channel<String>,
) -> Result<String, String> {
    let id = request["id"].as_str().ok_or("Missing task ID")?.to_owned();
    if request["stop"] == true {
        let mut active = ACTIVE.lock().unwrap();
        if active.as_ref().is_some_and(|(key, _)| key == &id) {
            if let Some((_, tx)) = active.take() {
                let _ = tx.send(());
            }
        }
        return Ok(String::new());
    }
    static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let download = request["download"] == true;
    let _guard = if download {
        Some(
            BUSY.try_lock()
                .map_err(|_| "Transfer already running".to_owned())?,
        )
    } else {
        None
    };
    let (tx, mut stop) = oneshot::channel();
    let _running = if download {
        *ACTIVE.lock().unwrap() = Some((id, tx));
        Some(Running)
    } else {
        None
    };
    let system =
        PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing SystemRoot")?).join("System32");
    let mut child = Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"))
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("hub.ps1"),
        ])
        .env("ARCHIVIST_HUB", request.to_string())
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut lines = BufReader::new(child.stdout.take().ok_or("Missing output")?).lines();
    let mut last = String::new();
    let mut tick = tokio::time::interval(Duration::from_millis(500));
    let mut partial: Option<(u64, PathBuf)> = None;
    loop {
        tokio::select! {
            _=&mut stop, if download=>{
                // End the PowerShell tree, including its curl or hf child.
                if let Some(pid)=child.id(){
                    let killed=Command::new(system.join("taskkill.exe"))
                        .args(["/PID",&pid.to_string(),"/T","/F"]).creation_flags(0x08000000)
                        .output().await.map_err(|e|e.to_string())?;
                    if killed.status.success(){let _=child.wait().await;return Err("Stopped".into());}
                    if child.try_wait().map_err(|e|e.to_string())?.is_none(){
                        let _=progress.send("!stop".into());
                        let (tx,rx)=oneshot::channel();
                        stop=rx;
                        *ACTIVE.lock().unwrap()=Some((request["id"].as_str().unwrap().into(),tx));
                    }else{break;}
                }
            }
            _=tick.tick(), if partial.is_some()=>{
                if let Some((base,path))=&partial {
                    let mut target=path.clone();
                    if request["cli"]==true {
                        if let Some(parent)=path.parent(){
                            if let Ok(mut files)=tokio::fs::read_dir(parent).await {
                                while let Ok(Some(entry))=files.next_entry().await {
                                    if entry.file_name().to_string_lossy().ends_with(".incomplete") {
                                        target=entry.path();
                                    }
                                }
                            }
                        }
                    }
                    if let Ok(meta)=tokio::fs::metadata(target).await {
                        let _=progress.send(format!("@{}",base.saturating_add(meta.len())));
                    }
                }
            }
            line=lines.next_line()=>{
                let Some(line)=line.map_err(|e|e.to_string())? else {break};
                if let Some(data)=line.strip_prefix('#'){
                    partial=data.split_once('|').and_then(|(n,p)|Some((n.parse().ok()?,p.into())));
                } else if line.starts_with('[')||line.starts_with('@'){
                    partial=None;
                    let _=progress.send(line.clone());
                }
                last=line;
            }
        }
    }
    if !child.wait().await.map_err(|e| e.to_string())?.success() {
        return Err(if last.starts_with("Error:") {
            last
        } else {
            "PowerShell failed".into()
        });
    }
    Ok(last)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use serde_json::json;
    use tauri::ipc::Channel;

    #[tokio::test]
    async fn rejects_foreign_hosts_before_sending_credentials() {
        let request = json!({"id":"invalid","url":"https://huggingface.co.invalid/user/model","token":"hf_example"});
        let error = hub_transfer(request, Channel::new(|_| Ok(())))
            .await
            .unwrap_err();
        assert!(
            error.contains("Expected a Hugging Face repository URL"),
            "{error}"
        );
        assert!(!error.contains("hf_example"));
    }

    #[tokio::test]
    async fn stops_only_the_matching_transfer() {
        let mut running = Box::pin(hub_transfer(
            json!({"id":"target","download":true,"url":"invalid"}),
            Channel::new(|_| Ok(())),
        ));
        tokio::select! {
            result=&mut running=>panic!("Unexpected early completion: {result:?}"),
            _=tokio::time::sleep(Duration::from_millis(10))=>{}
        }
        for id in ["other", "target"] {
            hub_transfer(json!({"id":id,"stop":true}), Channel::new(|_| Ok(())))
                .await
                .unwrap();
            assert_eq!(ACTIVE.lock().unwrap().is_some(), id == "other");
        }
        let result = running.await.unwrap_err();
        assert!(
            result == "Stopped" || result.contains("Expected a Hugging Face repository URL"),
            "{result}"
        );
    }
}
