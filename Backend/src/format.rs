//! Shared human-readable formatting and display identity helpers.
//! Raw numeric values in JSON manifests and SQLite remain untouched.

pub const SNAPSHOT_TAG: &str = "no-published-release";

pub fn bytes(value: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    if value < 1024 {
        return format!("{value} B");
    }
    let mut scaled = value as f64;
    let mut k = 0usize;
    while scaled >= 1024.0 && k < UNITS.len() - 1 {
        scaled /= 1024.0;
        k += 1;
    }
    if k < UNITS.len() - 1 && (scaled * 100.0).round() / 100.0 >= 1024.0 {
        scaled /= 1024.0;
        k += 1;
    }
    format!("{scaled:.2} {}", UNITS[k])
}

pub fn rate(bytes_per_sec: u64) -> String {
    format!("{}/s", bytes(bytes_per_sec))
}

pub fn duration_ms(ms: u64) -> String {
    let total_secs = (ms + 500) / 1000;
    let h = total_secs / 3600;
    let m = (total_secs / 60) % 60;
    let s = total_secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn display_tag(tag: &str) -> &str {
    if tag == SNAPSHOT_TAG {
        "Source"
    } else {
        tag
    }
}

pub fn display_repo(repo: &str) -> (&'static str, &str) {
    if let Some(rest) = repo.strip_prefix("hf/models/") {
        ("Hugging Face · Model", rest)
    } else if let Some(rest) = repo.strip_prefix("hf/datasets/") {
        ("Hugging Face · Dataset", rest)
    } else if let Some(rest) = repo.strip_prefix("hf/spaces/") {
        ("Hugging Face · Space", rest)
    } else {
        ("GitHub", repo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_size_formatting_matches_spec() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1024), "1.00 KiB");
        assert_eq!(bytes(11_431_215_791), "10.65 GiB");
        assert_eq!(rate(2_097_152), "2.00 MiB/s");
        assert_eq!(bytes(1024 * 1024 - 1), "1.00 MiB");
        assert_eq!(duration_ms(18_000), "00:00:18");
        assert_eq!(duration_ms(10_000), "00:00:10");
        assert_eq!(display_tag(SNAPSHOT_TAG), "Source");
        assert_eq!(display_tag("v1.2.3"), "v1.2.3");
        assert_eq!(
            display_repo("hf/models/TelegramMessenger/TinyASR"),
            ("Hugging Face · Model", "TelegramMessenger/TinyASR")
        );
        assert_eq!(
            display_repo("hf/datasets/TelegramMessenger/TinyASR"),
            ("Hugging Face · Dataset", "TelegramMessenger/TinyASR")
        );
        assert_eq!(
            display_repo("hf/spaces/TelegramMessenger/TinyASR"),
            ("Hugging Face · Space", "TelegramMessenger/TinyASR")
        );
        assert_eq!(
            display_repo("TelegramMessenger/TinyASR"),
            ("GitHub", "TelegramMessenger/TinyASR")
        );
    }
}
