use super::*;
use std::sync::{LazyLock, Mutex};
use std::time::Instant;

#[derive(Default)]
struct State {
    active: bool,
    last: Option<Instant>,
    batches: usize,
    archives: usize,
    peak: usize,
    throttled: usize,
    width: usize,
    eco: bool,
    paused: bool,
    cancel: bool,
    phase: String,
    file: String,
    total: u64,
    bytes: u64,
    files: usize,
    done: usize,
    cached: usize,
    read: u64,
    start: Option<Instant>,
    paused_at: Option<Instant>,
    delay: Duration,
}
static STATUS: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State::default()));
thread_local! {static HERE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub struct Session;
impl Session {
    pub fn start(action: &str, width: usize, eco: bool) -> Result<Self> {
        let mut s = STATUS.lock().unwrap();
        ensure!(!s.active, "Another repair is running");
        *s = State {
            active: true,
            width: width.clamp(1, 4),
            eco,
            phase: action.into(),
            start: Some(Instant::now()),
            ..Default::default()
        };
        HERE.set(true);
        Ok(Self)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        HERE.set(false);
        *STATUS.lock().unwrap() = State::default();
    }
}
#[tauri::command]
pub fn repair_status(command: String) -> Value {
    let mut s = STATUS.lock().unwrap();
    if s.active && s.phase != "commit" {
        match command.as_str() {
            "pause" if !s.paused => {
                s.paused = true;
                s.paused_at = Some(Instant::now())
            }
            "resume" => {
                s.paused = false;
                if let Some(t) = s.paused_at.take() {
                    s.delay += t.elapsed()
                }
            }
            "cancel" => {
                s.cancel = true;
                s.paused = false
            }
            _ => {}
        }
    }
    let elapsed = s
        .start
        .map(|t| {
            s.paused_at
                .unwrap_or_else(Instant::now)
                .duration_since(t)
                .saturating_sub(s.delay)
                .as_secs_f64()
        })
        .unwrap_or_default();
    let idle = s.last.map(|t| t.elapsed().as_secs()).unwrap_or(0);
    json!({"waiting":s.active&&!s.paused&&idle>=5,"idle":idle,"width":s.width,"peak":s.peak,"batches":s.batches,"archives":s.archives,"throttled":s.throttled,"priority":low(),"active":s.active,"paused":s.paused,"phase":s.phase,"file":s.file,"total":s.total,"bytes":s.bytes,"done":s.done,"files":s.files,"cached":s.cached,"speed":s.read as f64/elapsed.max(0.01),"cancel":s.cancel})
}
pub fn check() -> Result<()> {
    if !HERE.get() {
        return Ok(());
    }
    loop {
        {
            let s = STATUS.lock().unwrap();
            ensure!(!s.cancel, "Repair cancelled");
            if !s.paused {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}
pub fn phase(name: &str) -> Result<()> {
    if HERE.get() {
        check()?;
        let mut s = STATUS.lock().unwrap();
        ensure!(!s.cancel, "Repair cancelled");
        if name == "inventory" {
            s.total = 0;
            s.files = 0;
            s.done = 0;
            s.cached = 0;
            s.read = 0;
            s.bytes = 0;
            s.start = Some(Instant::now());
            s.delay = Duration::ZERO;
        }
        s.last = Some(Instant::now());
        s.phase = name.into();
        s.file.clear();
    }
    Ok(())
}
pub fn add(size: u64) {
    if HERE.get() {
        let mut s = STATUS.lock().unwrap();
        s.last = Some(Instant::now());
        s.total = s.total.saturating_add(size);
        s.files += 1;
    }
}
pub fn begin(name: &str) {
    if HERE.get() {
        let mut s = STATUS.lock().unwrap();
        s.last = Some(Instant::now());
        s.file = name.into();
        s.phase = "scan".into();
    }
}
pub fn finish(cached: u64, hit: bool) {
    if HERE.get() {
        let mut s = STATUS.lock().unwrap();
        s.last = Some(Instant::now());
        s.bytes += cached;
        s.done += 1;
        s.cached += usize::from(hit);
    }
}
pub struct Reader<R>(pub R, pub bool);
impl<R: Read> Read for Reader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        check().map_err(|_| std::io::Error::other("Repair cancelled"))?;
        let n = self.0.read(buf)?;
        if HERE.get() && self.1 && n > 0 && (STATUS.lock().unwrap().eco || pressure() || low()) {
            STATUS.lock().unwrap().throttled += 1;
            std::thread::sleep(Duration::from_millis(1));
        }
        if HERE.get() && n > 0 {
            let mut s = STATUS.lock().unwrap();
            // Decompression is active work, but only source bytes belong in the total.
            s.last = Some(Instant::now());
            if self.1 {
                s.bytes += n as u64;
                s.read += n as u64;
            }
        }
        Ok(n)
    }
}

pub fn width() -> usize {
    if HERE.get() {
        STATUS.lock().unwrap().width
    } else {
        1
    }
}
pub fn worker<T>(f: impl FnOnce() -> T) -> T {
    HERE.set(true);
    f()
}
#[test]
fn controls_and_bounds() -> Result<()> {
    let _s = Session::start("scan", 99, false)?;
    assert_eq!(width(), 4);
    let root = new_dir(&std::env::temp_dir(), "repair-cache")?;
    let db = open_library(Path::new(":memory:"))?;
    for i in 0..70 {
        fs::write(root.join(i.to_string()), "abc")?;
    }
    let scan = || -> Result<usize> {
        let mut files = std::collections::BTreeMap::new();
        repair::inspect(
            &root,
            &root,
            true,
            &mut files,
            &mut Vec::new(),
            Some(&db),
            true,
        )?;
        assert_eq!(files.len(), 70);
        Ok(STATUS.lock().unwrap().cached)
    };
    assert_eq!(scan()?, 0);
    assert_eq!(scan()?, 70);
    fs::write(root.join("1"), "updated")?;
    assert_eq!(scan()?, 69);
    fs::remove_dir_all(root)?;
    repair_status("pause".into());
    assert_eq!(repair_status("status".into())["paused"], true);
    repair_status("resume".into());
    check()?;
    repair_status("cancel".into());
    assert!(check().is_err());
    Ok(())
}

// Sample aggregate host load at most twice per second, independent of file count.
#[cfg(windows)]
fn pressure() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }
    static SAMPLE: Mutex<Option<(Instant, u64, u64, bool)>> = Mutex::new(None);
    let mut sample = SAMPLE.lock().unwrap();
    if let Some((then, _, _, busy)) = *sample {
        if then.elapsed() < Duration::from_millis(500) {
            return busy;
        }
    }
    let (mut idle, mut kernel, mut user) = (0, 0, 0);
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return false;
    }
    let total = kernel + user;
    let busy = sample.is_some_and(|(_, last, prev, _)| {
        idle.saturating_sub(prev) * 5 < total.saturating_sub(last)
    });
    *sample = Some((Instant::now(), total, idle, busy));
    busy
}
#[cfg(not(windows))]
fn pressure() -> bool {
    false
}

use std::sync::atomic::{AtomicUsize, Ordering};
static DOWNLOADS: AtomicUsize = AtomicUsize::new(0);
pub struct Download;
impl Download {
    pub fn begin() -> Self {
        DOWNLOADS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}
impl Drop for Download {
    fn drop(&mut self) {
        DOWNLOADS.fetch_sub(1, Ordering::Relaxed);
    }
}
fn low() -> bool {
    DOWNLOADS.load(Ordering::Relaxed) > 0
}
pub fn batch(n: usize) {
    if HERE.get() {
        let mut s = STATUS.lock().unwrap();
        s.batches += 1;
        s.peak = s.peak.max(n);
    }
}
pub fn archive() {
    if HERE.get() {
        STATUS.lock().unwrap().archives += 1;
    }
}
