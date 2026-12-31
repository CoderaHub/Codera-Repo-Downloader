//! The build embeds the manifest in the PE and appends raw deflate streams in order.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read, Seek, SeekFrom},
    os::windows::{fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
};

const MANIFEST: &str = include_str!("runtime.json");
#[derive(Deserialize)]
struct Bundle {
    version: String,
    files: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    path: String,
    size: u64,
    packed: u64,
    sha: String,
}

fn plain(path: &Path, directory: bool) -> Result<()> {
    let m = fs::symlink_metadata(path)?;
    ensure!(
        m.file_attributes() & 0x400 == 0 && m.is_dir() == directory,
        "Unexpected runtime link or file"
    );
    Ok(())
}

fn directory(path: &Path) -> Result<()> {
    if !path.try_exists()? {
        fs::create_dir_all(path)?;
    }
    plain(path, true)
}

fn checked_file(base: &Path, e: &Entry, create: bool) -> Result<PathBuf> {
    let mut path = base.to_owned();
    let mut parts = e.path.split('/').peekable();
    while let Some(part) = parts.next() {
        ensure!(
            !part.is_empty() && !part.contains(['\\', ':']) && !part.ends_with(['.', ' ']),
            "Invalid embedded path"
        );
        path.push(part);
        if parts.peek().is_some() {
            if create {
                directory(&path)?;
            } else {
                plain(&path, true)?;
            }
        }
    }
    Ok(path)
}

fn validate(base: &Path, files: &[Entry]) -> Result<()> {
    plain(base, true)?;
    for e in files {
        let path = checked_file(base, e, false)?;
        plain(&path, false)?;
        let mut src = io::BufReader::with_capacity(262144, fs::File::open(path)?);
        let mut digest = Sha256::new();
        ensure!(
            crate::digest_reader(&mut src, &mut digest)? == e.size
                && crate::hex_digest(digest.finalize()) == e.sha,
            "Runtime checksum mismatch"
        );
    }
    Ok(())
}

fn extract(stage: &Path, files: &[Entry]) -> Result<()> {
    let needed: u64 = files.iter().map(|e| e.size).sum();
    ensure!(
        fs2::available_space(stage)? >= needed + (32 << 20),
        "Not enough space for WebView2 ({} MiB needed)",
        (needed >> 20) + 32
    );
    let total: u64 = files.iter().map(|e| e.packed).sum();
    let mut src = io::BufReader::with_capacity(262144, fs::File::open(env::current_exe()?)?);
    src.seek(SeekFrom::End(-(total as i64)))?;
    for e in files {
        let mut out = io::BufWriter::with_capacity(
            262144,
            fs::File::create_new(checked_file(stage, e, true)?)?,
        );
        if e.size != 0 {
            let mut stream =
                flate2::read::DeflateDecoder::new(src.by_ref().take(e.packed)).take(e.size + 1);
            ensure!(
                io::copy(&mut stream, &mut out)? == e.size,
                "Truncated WebView2 payload"
            );
            io::Write::flush(&mut out)?;
        } else {
            src.seek_relative(e.packed as i64)?;
        }
    }
    validate(stage, files)?;
    // Fixed Version 120+ needs read/execute access for both AppContainer groups.
    let status = std::process::Command::new(
        PathBuf::from(env::var_os("SystemRoot").context("Missing SystemRoot")?)
            .join("System32/icacls.exe"),
    )
    .arg(stage)
    .args([
        "/grant",
        "*S-1-15-2-1:(OI)(CI)(RX)",
        "*S-1-15-2-2:(OI)(CI)(RX)",
        "/Q",
    ])
    .creation_flags(0x08000000)
    .status()?;
    ensure!(status.success(), "Unable to set WebView2 read permissions");
    Ok(())
}

pub fn prepare() -> Result<PathBuf> {
    ensure!(cfg!(target_arch = "x86_64"), "Expected a Windows x64 build");
    let bundle: Bundle = serde_json::from_str(MANIFEST)?;
    let local =
        PathBuf::from(env::var_os("LOCALAPPDATA").context("Local application data unavailable")?);
    ensure!(local.is_absolute(), "Invalid local application data path");
    let root = local.join("GitHubReleaseArchivist");
    directory(&root)?;
    let cache = root.join("Runtime");
    directory(&cache)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(cache.join("extract.lock"))?;
    fs2::FileExt::lock_exclusive(&lock)?;
    let name = format!(
        "{}-x64-{}",
        bundle.version,
        &crate::hex_digest(Sha256::digest(MANIFEST))[..16]
    );
    let dest = cache.join(&name);
    let stage = cache.join(format!("{name}.partial"));
    if stage.try_exists()? {
        plain(&stage, true)?;
        fs::remove_dir_all(&stage)?;
    }
    if validate(&dest, &bundle.files).is_ok() {
        return Ok(dest);
    }
    fs::create_dir(&stage)?;
    if let Err(err) = extract(&stage, &bundle.files) {
        let _ = fs::remove_dir_all(&stage);
        return Err(err);
    }
    let old = cache.join(uuid::Uuid::new_v4().to_string());
    if dest.try_exists()? {
        plain(&dest, true)?;
        fs::rename(&dest, &old).context("Close other instances before repairing WebView2")?;
    }
    if let Err(error) = fs::rename(&stage, &dest) {
        if old.exists() {
            let _ = fs::rename(&old, &dest);
        }
        return Err(error.into());
    }
    if old.exists() {
        let _ = fs::remove_dir_all(old);
    }
    Ok(dest)
}
