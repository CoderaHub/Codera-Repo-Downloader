//! Resolve a Microsoft Fixed Version Runtime before Tauri starts any workers.
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const FOLDER: &str = "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER";

fn complete(path: &Path) -> bool {
    ["msedgewebview2.exe", "msedge.dll", "icudtl.dat"]
        .iter()
        .all(|name| path.join(name).is_file())
}

fn find(root: &Path) -> Option<PathBuf> {
    if complete(root) {
        return Some(root.to_owned());
    }
    fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|path| complete(path))
        .max_by_key(|path| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .split('.')
                .filter_map(|s| s.parse::<u32>().ok())
                .collect::<Vec<_>>()
        })
}

pub fn configure() {
    if env::var_os(FOLDER).is_some_and(|v| !v.is_empty()) {
        return;
    }
    let adjacent = env::current_exe()
        .ok()
        .and_then(|exe| find(&exe.parent()?.join("webview2")));
    let selected = adjacent.or_else(|| {
        let programs = PathBuf::from(env::var_os("LOCALAPPDATA")?).join("Programs");
        find(&programs.join("github-release-archivist-webview2"))
    });
    // Leave Evergreen discovery to Microsoft's loader when there is no private runtime.
    if let Some(path) = selected {
        env::set_var(FOLDER, path)
    }
}

pub fn startup_error(error: impl std::fmt::Display) -> ! {
    let text=format!("GitHub Release Archivist could not start.\nKeep the complete webview2 folder next to the executable on a local drive, or install Microsoft WebView2 Runtime.\n\nتعذر التشغيل. تأكد من وجود مجلد webview2 كاملًا بجوار البرنامج على قرص محلي.\n\nНе удалось запустить приложение. Проверьте папку webview2 рядом с программой.\n\n{error}");
    eprintln!("{text}");
    if env::args_os().len() == 1 {
        #[link(name = "user32")]
        extern "system" {
            fn MessageBoxW(
                hwnd: *mut std::ffi::c_void,
                text: *const u16,
                title: *const u16,
                flags: u32,
            ) -> i32;
        }
        let msg: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        let title: Vec<u16> = "GitHub Release Archivist"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        // Both zero-terminated strings remain alive until the synchronous dialog closes.
        unsafe {
            MessageBoxW(std::ptr::null_mut(), msg.as_ptr(), title.as_ptr(), 16);
        }
    }
    std::process::exit(1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_layouts() -> std::io::Result<()> {
        let root = env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&root)?;
        assert!(find(&root).is_none());
        let fixture = |p: &Path| -> std::io::Result<()> {
            for file in ["msedgewebview2.exe", "msedge.dll", "icudtl.dat"] {
                fs::File::create_new(p.join(file))?;
            }
            Ok(())
        };
        for name in ["99.0", "100.0", "101.0"] {
            let dir = root.join(name);
            fs::create_dir(&dir)?;
            if name != "101.0" {
                fixture(&dir)?;
            }
        }
        assert_eq!(find(&root), Some(root.join("100.0")));
        fixture(&root)?;
        assert_eq!(find(&root), Some(root.clone()));
        fs::remove_dir_all(root)
    }
}
