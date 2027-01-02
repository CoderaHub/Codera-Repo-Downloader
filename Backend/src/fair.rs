//! Round robin by project, not by socket. Only readers requesting bytes participate.
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        atomic::{AtomicU64, Ordering},
        LazyLock, Mutex,
    },
    time::Duration,
};
use tokio::sync::oneshot;
static RATE: AtomicU64 = AtomicU64::new(0);
tokio::task_local! {pub static PROJECT:String;}
#[tauri::command]
pub fn set_bandwidth(kib: u64) {
    RATE.store(kib.min(10_000_000) * 1024, Ordering::Relaxed);
}
pub fn width(n: usize, count: usize) -> usize {
    if n == 0 {
        count.min(24)
    } else {
        n.min(24).min(count)
    }
    .max(1)
}
type Ticket = (usize, oneshot::Sender<()>);
#[derive(Default)]
struct Scheduler {
    keys: VecDeque<String>,
    queues: HashMap<String, VecDeque<Ticket>>,
    running: bool,
    service: HashMap<String, u64>,
    floor: u64,
}
impl Scheduler {
    fn push(&mut self, k: String, t: Ticket) {
        if !self.queues.contains_key(&k) {
            self.keys.push_back(k.clone())
        }
        self.queues.entry(k).or_default().push_back(t);
    }
    fn pop(&mut self) -> Option<Ticket> {
        while let Some(k) = self.keys.pop_front() {
            // Small HTTP frames must not make a project lose its byte share.
            let own = self.service.get(&k).copied().unwrap_or(self.floor);
            if self
                .keys
                .iter()
                .any(|other| self.service.get(other).copied().unwrap_or(self.floor) < own)
            {
                self.keys.push_back(k);
                continue;
            }
            let q = self.queues.get_mut(&k).unwrap();
            let t = q.pop_front().unwrap();
            if q.is_empty() {
                self.queues.remove(&k);
            } else {
                self.keys.push_back(k.clone())
            }
            if !t.1.is_closed() {
                self.floor = own;
                self.service
                    .insert(k.clone(), own.saturating_add(t.0 as u64));
                return Some(t);
            }
        }
        self.service.clear();
        self.floor = 0;
        self.running = false;
        None
    }
}
static FAIR: LazyLock<Mutex<Scheduler>> = LazyLock::new(Default::default);
async fn serve() {
    let mut due = tokio::time::Instant::now();
    loop {
        let ticket = { FAIR.lock().unwrap().pop() };
        let Some((n, tx)) = ticket else { return };
        let rate = RATE.load(Ordering::Relaxed);
        if rate > 0 {
            let now = tokio::time::Instant::now();
            if due > now {
                tokio::time::sleep_until(due).await
            }
            due = due.max(tokio::time::Instant::now() - Duration::from_millis(3));
        } else {
            tokio::task::yield_now().await;
        }
        if tx.send(()).is_ok() && rate > 0 {
            due += Duration::from_secs_f64(n as f64 / rate as f64);
            // Preserve the budget even when the next read arrives just after this grant.
            if due > tokio::time::Instant::now() + Duration::from_millis(1) {
                tokio::time::sleep_until(due).await;
            }
        }
    }
}
pub async fn acquire(key: &str, mut bytes: usize) {
    while bytes > 0 {
        let rate = RATE.load(Ordering::Relaxed);
        let n = bytes.min(if rate == 0 {
            65536
        } else {
            (rate as usize / 20).clamp(1, 65536)
        });
        let (tx, rx) = oneshot::channel();
        {
            let mut s = FAIR.lock().unwrap();
            s.push(key.into(), (n, tx));
            if !s.running {
                s.running = true;
                tokio::spawn(serve());
            }
        }
        let _ = rx.await;
        bytes -= n;
    }
}
pub async fn consume(n: usize) {
    if let Ok(k) = PROJECT.try_with(Clone::clone) {
        acquire(&k, n).await;
    }
}
#[test]
fn project_round_robin_and_cancel() {
    let mut q = Scheduler::default();
    let mut live = vec![];
    for (i, key) in ["a", "a", "a", "b", "c", "b"].iter().enumerate() {
        let (tx, rx) = oneshot::channel();
        q.push(key.to_string(), (i, tx));
        if i != 4 {
            live.push(rx);
        }
    }
    assert_eq!(
        std::iter::from_fn(|| q.pop().map(|v| v.0)).collect::<Vec<_>>(),
        vec![0, 3, 1, 2, 5]
    );
    assert_eq!((width(0, 10000), width(3, 4), width(1, 5)), (24, 3, 1));
}

// Replace intermediate samples in a 90 ms window. Terminal updates stay immediate.
pub fn progress(app: &tauri::AppHandle, p: serde_json::Value) {
    use tauri::Emitter;
    type Samples = HashMap<(String, String), serde_json::Value>;
    static SAMPLES: LazyLock<Mutex<Samples>> = LazyLock::new(Default::default);
    let key = (crate::s(&p, "id"), crate::s(&p, "file"));
    let mut samples = SAMPLES.lock().unwrap();
    if p["state"] != "downloading" {
        samples.remove(&key);
        let _ = app.emit("progress", p);
        return;
    }
    let first = samples.is_empty();
    samples.insert(key, p);
    if first {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(90)).await;
            let mut batch = SAMPLES.lock().unwrap();
            if !batch.is_empty() {
                let _ = app.emit(
                    "progress-batch",
                    batch.drain().map(|(_, p)| p).collect::<Vec<_>>(),
                );
            }
        });
    }
}
