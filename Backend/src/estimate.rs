use super::*;
use std::{collections::VecDeque, sync::Mutex};

// A hint is never an Asset.size, a Range boundary or an integrity check.
// One optional lookup per batch. Later tags use the last verified source length.
static HINTS: Mutex<VecDeque<(String, u64)>> = Mutex::new(VecDeque::new());

pub(super) fn hint(batch: &str) -> Option<u64> {
    HINTS
        .lock()
        .ok()?
        .iter()
        .find(|(id, _)| id == batch)
        .map(|p| p.1)
}

pub(super) fn remember(batch: &str, bytes: u64) {
    if let Ok(mut cache) = HINTS.lock() {
        cache.retain(|(id, _)| id != batch);
        cache.push_front((batch.to_owned(), bytes));
        cache.truncate(128);
    }
}

#[derive(Deserialize)]
struct Tree {
    truncated: bool,
    tree: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    path: String,
    size: Option<u64>,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Summary {
    pub estimated: u64,
    bytes: u64,
    files: usize,
    largest: String,
    largest_bytes: u64,
    largest_files: usize,
}

fn projected(tree: Tree) -> Option<Summary> {
    if tree.truncated {
        return None;
    }
    let mut total = 0u64;
    let mut bytes = 0u64;
    let mut files = 0;
    let mut groups = std::collections::BTreeMap::<String, (u64, usize)>::new();
    for node in tree.tree {
        if node.kind != "blob" {
            continue;
        }
        let length = node.size?;
        bytes = bytes.checked_add(length)?;
        files += 1;
        let group = node.path.split_once('/').map_or("/", |(dir, _)| dir);
        let entry = groups.entry(group.to_owned()).or_default();
        entry.0 = entry.0.checked_add(length)?;
        entry.1 += 1;
        let ext = node.path.rsplit('.').next()?.to_ascii_lowercase();
        // ZIP overhead plus a rough compression ratio by content type.
        let percent = match ext.as_str() {
            "zip" | "7z" | "gz" | "bz2" | "xz" | "zst" | "rar" | "png" | "jpg" | "jpeg"
            | "webp" | "mp3" | "mp4" | "mkv" | "webm" | "woff2" | "pdf" => 100,
            "rs" | "js" | "ts" | "tsx" | "css" | "c" | "cpp" | "h" | "py" | "java" | "txt"
            | "json" | "html" | "svg" | "md" | "xml" | "csv" | "lock" | "yml" | "yaml" => 30,
            _ => 65,
        };
        let overhead = 180 + 2 * node.path.len() as u64;
        total = total
            .checked_add(length.checked_mul(percent)? / 100)?
            .checked_add(overhead)?;
    }
    let (largest, (largest_bytes, largest_files)) =
        groups.into_iter().max_by_key(|(_, (size, _))| *size)?;
    Some(Summary { estimated: total, bytes, files, largest, largest_bytes, largest_files })
}

pub(super) async fn lookup(c: &Client, url: &str) -> Option<Summary> {
    if accounts::skip_optional_request() {
        return None;
    }
    let mut u = Url::parse(url).ok()?;
    if !official(&u) || u.host_str()? != "api.github.com" || !u.path().starts_with("/repos/") {
        return None;
    }
    let (prefix, reference) = u.path().split_once("/zipball/")?;
    if reference.is_empty() || reference.contains('/') || prefix.split('/').count() != 4 {
        return None;
    }
    u.set_path(&format!("{prefix}/git/trees/{reference}"));
    u.set_query(Some("recursive=1"));
    let req = accounts::get(c, u.as_str()).await.ok()?;
    let response = accounts::send(req).await.ok()?;
    let mut response = accounts::download_response(response).await.ok()?;
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if data.len() + chunk.len() > 4 * 1024 * 1024 {
            return None;
        }
        data.extend_from_slice(&chunk);
    }
    projected(serde_json::from_slice(&data).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estimate_respects_tree_and_archive_types() {
        let mut tree: Tree = serde_json::from_value(json!({"truncated":false,"tree":[
            {"type":"blob","path":"x.gz","size":1000000},
            {"type":"blob","path":"a.rs","size":100000},
            {"type":"tree","path":"empty"}
        ]}))
        .unwrap();
        assert!(
            projected(serde_json::from_value(json!({"truncated":true,"tree":[]})).unwrap()).is_none()
        );
        assert!(
            projected(Tree {
                truncated: false,
                tree: tree.tree.split_off(2)
            }).is_none()
        );
        let info = projected(tree).unwrap();
        assert_eq!((info.estimated, info.files, info.bytes), (1030376, 2, 1100000));
    }

    #[test]
    fn distinguishes_models_from_code_and_rejects_incomplete_data() {
        let tree = |size| serde_json::from_value(json!({"truncated":false,"tree":[
            {"type":"blob","path":"models/a.gz","size":950},
            {"type":"blob","path":"models/nested/b.gz","size":size},
            {"type":"blob","path":"src/main.rs","size":100},
            {"type":"commit","path":"submodule"}
        ]})).unwrap();
        let info = projected(tree(Some(200u64))).unwrap();
        assert_eq!((info.largest.as_str(), info.largest_bytes, info.largest_files), ("models", 1150, 2));
        assert_eq!((info.bytes, info.files), (1250, 3));
        assert!(projected(tree(None)).is_none());
        assert!(projected(tree(Some(u64::MAX))).is_none());
    }

    #[tokio::test]
    #[ignore = "Reads only GitHub tree metadata, never the source archive"]
    async fn tinytranslate_estimate() {
        let url = "https://api.github.com/repos/dkaraush/tinytranslate/zipball/7a5531ca12c0712394664dd7dc9f94d888c9a6c5";
        let n = lookup(&client().unwrap(), url).await.unwrap();
        assert!((1_400_000_000..1_550_000_000).contains(&n.estimated));
        assert_eq!((n.bytes, n.files), (1_491_549_015, 283));
        assert_eq!((n.largest.as_str(), n.largest_bytes, n.largest_files), ("models", 1_487_166_869, 248));
    }
}
