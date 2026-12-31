use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};

#[tauri::command]
pub async fn hub_transfer(
    request: serde_json::Value,
    progress: tauri::ipc::Channel<String>,
) -> Result<String, String> {
    static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = BUSY
        .try_lock()
        .map_err(|_| "Transfer already running".to_owned())?;
    let shell =
        std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing SystemRoot")?)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut child = tokio::process::Command::new(shell)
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
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        if line.starts_with('[') {
            let _ = progress.send(line.clone());
        }
        last = line;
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
