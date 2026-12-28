//! Stream native archives, then verify all entries before removing inputs.
use super::*;
use sevenz_rust2::{
    encoder_options::Lzma2Options, ArchiveEntry, ArchiveReader, ArchiveWriter, Password,
};
use std::collections::BTreeMap;
use std::io::{BufReader, BufWriter};
type Files = BTreeMap<String, String>;
pub fn extension(engine: &str) -> &str {
    match engine {
        "7z" | "tar.gz" | "tar.xz" => engine,
        _ => "zip",
    }
}
const BUFFER: usize = 256 * 1024;

fn packed_extension(key: &str) -> bool {
    matches!(
        Path::new(key)
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "zip"
            | "7z"
            | "gz"
            | "xz"
            | "rar"
            | "zst"
            | "zstd"
            | "lz4"
            | "lzma"
            | "tgz"
            | "txz"
            | "tbz"
            | "tbz2"
            | "bz2"
            | "cab"
            | "msi"
            | "msix"
            | "msixbundle"
            | "appx"
            | "appxbundle"
            | "nupkg"
            | "apk"
            | "aab"
            | "ipa"
            | "jar"
            | "war"
            | "whl"
            | "xpi"
            | "vsix"
            | "dmg"
            | "deb"
            | "rpm"
            | "appimage"
            | "snap"
            | "png"
            | "jpg"
            | "jpeg"
            | "webp"
            | "avif"
            | "mp3"
            | "mp4"
            | "flac"
            | "webm"
    )
}

pub(super) fn buffered(file: fs::File) -> BufReader<fs::File> {
    BufReader::with_capacity(BUFFER, file)
}

// Large self-extracting packages often have an uncompressed bootstrap stub.
// Probe only 48 KiB of the payload and always rewind before handing the same
// input to the encoder. A misclassification affects size only, never integrity.
pub(super) fn store_file(
    key: &str,
    file: &mut (impl Read + std::io::Seek),
    size: u64,
) -> Result<bool> {
    if packed_extension(key) {
        return Ok(true);
    }
    if size < 4 * 1024 * 1024
        || !matches!(
            Path::new(key)
                .extension()
                .and_then(|v| v.to_str())
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "exe" | "bin" | "run" | "pkg" | "iso" | "img" | "dat"
        )
    {
        return Ok(false);
    }
    let mut sample = [0u8; 16 * 1024];
    let mut probe = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    for quarter in 1..=3 {
        file.seek(std::io::SeekFrom::Start(size / 4 * quarter))?;
        file.read_exact(&mut sample)?;
        probe.write_all(&sample)?;
    }
    file.rewind()?;
    let compressed = probe.finish()?.len();
    Ok(compressed * 100 >= sample.len() * 3 * 99)
}

// Tar applies one compression policy to the entire stream. Spend less CPU
// only when almost all bytes belong to already compressed package formats.
fn mostly_packed(folder: &Path, files: &Files) -> Result<bool> {
    let mut packed = 0u64;
    let mut other = 0u64;
    for key in files.keys() {
        let len = folder.join(key).metadata()?.len();
        if packed_extension(key) {
            packed = packed.saturating_add(len);
        } else {
            other = other.saturating_add(len);
        }
    }
    Ok(packed >= 8 * 1024 * 1024 && other <= packed / 100)
}
pub fn special(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("7z" | "xz" | "gz")
    )
}
pub struct PartialArchive(pub PathBuf);
impl Drop for PartialArchive {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
pub async fn compression_slot(eco: bool) -> Result<tokio::sync::SemaphorePermit<'static>> {
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
    Ok(SLOTS.acquire_many(if eco { 2 } else { 1 }).await?)
}
pub fn create(path: &Path, folder: &Path, files: &Files, flat: bool, eco: bool) -> Result<()> {
    let mut output = BufWriter::with_capacity(BUFFER, fs::File::create_new(path)?);
    let name = |k: &str| {
        if flat {
            k.to_owned()
        } else {
            format!("{}/{k}", folder.file_name().unwrap().to_string_lossy())
        }
    };
    if path.extension().is_some_and(|s| s == "7z") {
        let mut ar = ArchiveWriter::new(&mut output)?;
        for key in files.keys() {
            // Recompressing an existing Zip is costly and seldom reduces its size.
            let src = folder.join(key);
            let mut file = fs::File::open(&src)?;
            let size = file.metadata()?.len();
            let method = if store_file(key, &mut file, size)? {
                sevenz_rust2::EncoderConfiguration::new(sevenz_rust2::EncoderMethod::COPY)
            } else {
                Lzma2Options::from_level(if eco { 0 } else { 2 }).into()
            };
            ar.set_content_methods(vec![method]);
            ar.push_archive_entry(
                ArchiveEntry::from_path(&src, name(key)),
                Some(buffered(file)),
            )?;
        }
        ar.finish()?;
    } else {
        let packed = mostly_packed(folder, files)?;
        let write = |writer: &mut dyn Write| -> Result<()> {
            let mut tar = tar::Builder::new(writer);
            for key in files.keys() {
                tar.append_file(name(key), &mut fs::File::open(folder.join(key))?)?;
            }
            tar.finish()?;
            Ok(())
        };
        if path.extension().is_some_and(|x| x == "gz") {
            let mut z = flate2::write::GzEncoder::new(
                &mut output,
                flate2::Compression::new(if packed {
                    0
                } else if eco {
                    1
                } else {
                    5
                }),
            );
            write(&mut z)?;
            z.finish()?;
        } else {
            let mut z = lzma_rust2::XzWriter::new(
                &mut output,
                lzma_rust2::XzOptions::with_preset(if eco || packed { 0 } else { 2 }),
            )?;
            write(&mut z)?;
            z.finish()?;
        }
    }
    output.flush()?;
    output.get_ref().sync_all()?;
    Ok(())
}
pub fn audit(path: &Path) -> Result<Files> {
    read(path).map(|x| x.0)
}
pub fn read(path: &Path) -> Result<(Files, String)> {
    inspect(path).map(|(f, m, _)| (f, m))
}
pub(super) fn inspect(path: &Path) -> Result<(Files, String, bool)> {
    let mut flat = None;
    let mut files = Files::new();
    let mut manifest = String::new();
    let mut add = |name: &str, r: &mut dyn Read| -> Result<()> {
        let parts: Vec<_> = name.split(['/', '\\']).collect();
        ensure!(
            parts.len() <= 2
                && parts
                    .iter()
                    .all(|n| !n.is_empty() && *n != "." && *n != ".." && !n.contains(':')),
            "Invalid entry"
        );
        ensure!(
            flat.get_or_insert(parts.len() == 1) == &(parts.len() == 1),
            "Mixed archive layout"
        );
        let k = *parts.last().unwrap();
        let digest = if k == "Manifest.json" {
            r.take(8 * 1024 * 1024 + 1).read_to_string(&mut manifest)?;
            ensure!(manifest.len() <= 8 * 1024 * 1024, "Oversized manifest");
            hash(manifest.as_bytes())?.1
        } else {
            hash(r)?.1
        };
        ensure!(
            files.insert(k.to_string(), digest).is_none(),
            "Duplicate entry"
        );
        Ok(())
    };
    let src = buffered(fs::File::open(path)?);
    if path.extension().is_some_and(|x| x == "7z") {
        let mut archive = ArchiveReader::new(src, Password::empty())?;
        archive.for_each_entries(|e, r| {
            if !e.is_directory {
                add(&e.name, r).map_err(|e| sevenz_rust2::Error::Other(e.to_string().into()))?;
            }
            Ok(true)
        })?;
    } else {
        let stream: Box<dyn Read> = if path.extension().is_some_and(|x| x == "gz") {
            Box::new(flate2::read::GzDecoder::new(src))
        } else {
            Box::new(lzma_rust2::XzReader::new(src, false))
        };
        let mut archive = tar::Archive::new(stream);
        for item in archive.entries()? {
            let mut item = item?;
            ensure!(
                item.header().entry_type().is_file(),
                "Unexpected archive member"
            );
            let name = item.path()?.to_string_lossy().into_owned();
            add(&name, &mut item)?;
        }
        std::io::copy(&mut archive.into_inner(), &mut std::io::sink())?;
    }
    ensure!(!files.is_empty(), "Empty archive");
    Ok((files, manifest, flat.unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_release_formats_avoid_recompression() {
        for name in [
            "x.AppImage",
            "linux.DEB",
            "a.nupkg",
            "b.vsix",
            "x.rpm",
            "y.tar.zst",
            "app.msixbundle",
        ] {
            assert!(packed_extension(name), "{name}");
        }
        for name in [
            "data.tar",
            "notes.md",
            "Manifest.json",
            "source.zip.txt",
            "app.exe",
        ] {
            assert!(!packed_extension(name), "{name}");
        }
    }

    #[test]
    fn installer_probe_preserves_all_input_and_distinguishes_compressible_data() -> Result<()> {
        let size = 4 * 1024 * 1024;
        let mut file = std::io::Cursor::new(vec![0u8; size]);
        assert!(!store_file("setup.exe", &mut file, size as u64)?);
        assert_eq!(file.position(), 0);
        let mut state = 1u32;
        for byte in file.get_mut().iter_mut().skip(4096) {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *byte = state as u8;
        }
        assert!(store_file("installer.EXE", &mut file, size as u64)?);
        assert_eq!(file.position(), 0);
        assert_eq!(hash(&mut file)?.0, size as u64);
        Ok(())
    }
}
