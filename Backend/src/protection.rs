//! Credential Manager contains either the legacy printable value or a versioned,
//! user-scoped Windows DPAPI blob. Only the vault reads or writes credentials.
use super::valid_login;
use anyhow::{ensure, Result};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};

const LIMIT: usize = 2560;
const PREFIX: &[u8] = b"\0GRA\xff\x01";
const HEADER: usize = PREFIX.len() + 2;
const UI_FORBIDDEN: u32 = 1;

#[repr(C)]
struct Blob {
    len: u32,
    data: *mut u8,
}

#[link(name = "Crypt32")]
extern "system" {
    fn CryptProtectData(
        input: *const Blob,
        description: *const u16,
        entropy: *const Blob,
        reserved: *mut c_void,
        prompt: *mut c_void,
        flags: u32,
        output: *mut Blob,
    ) -> i32;
    fn CryptUnprotectData(
        input: *const Blob,
        description: *mut *mut u16,
        entropy: *const Blob,
        reserved: *mut c_void,
        prompt: *mut c_void,
        flags: u32,
        output: *mut Blob,
    ) -> i32;
}

#[link(name = "Kernel32")]
extern "system" {
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
}

struct Output(Blob);

impl Output {
    fn bytes(&self) -> Result<&[u8]> {
        let len = self.0.len as usize;
        ensure!(
            !self.0.data.is_null() && (1..=LIMIT).contains(&len),
            "Invalid Windows credential length"
        );
        // Only a successful DPAPI call constructs Output. The slice borrows
        // the owning guard and cannot outlive the allocation.
        Ok(unsafe { std::slice::from_raw_parts(self.0.data, len) })
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        if !self.0.data.is_null() {
            // DPAPI owns no references after returning. Erase its copy of
            // the plaintext before releasing the Windows allocation.
            unsafe {
                for i in 0..self.0.len as usize {
                    self.0.data.add(i).write_volatile(0);
                }
                LocalFree(self.0.data.cast());
            }
        }
    }
}

fn entropy(key: &str) -> Result<String> {
    ensure!(
        key == "active" || key.strip_prefix("account/").is_some_and(valid_login)
            || key.strip_prefix("hub/").is_some_and(|n| !n.is_empty() && n.len() <=128 &&
                n.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b))),
        "Invalid credential target"
    );
    // GitHub logins and Windows credential targets are case insensitive.
    Ok(format!(
        "GitHubReleaseArchivist/v1/{}",
        key.to_ascii_lowercase()
    ))
}

fn transform(context: &str, bytes: &[u8], protect: bool) -> Result<Output> {
    let input = Blob {
        len: bytes.len().try_into()?,
        data: bytes.as_ptr().cast_mut(),
    };
    let entropy = Blob {
        len: context.len().try_into()?,
        data: context.as_ptr().cast_mut(),
    };
    let mut output = Blob {
        len: 0,
        data: null_mut(),
    };
    // Input buffers remain borrowed for the synchronous call. Both are
    // read-only despite DATA_BLOB's mutable pointer. Omit LOCAL_MACHINE.
    let ok = unsafe {
        if protect {
            CryptProtectData(
                &input,
                null(),
                &entropy,
                null_mut(),
                null_mut(),
                UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                &entropy,
                null_mut(),
                null_mut(),
                UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    ensure!(ok != 0, "Windows credential protection failed");
    Ok(Output(output))
}

fn checked_text<'a>(key: &str, bytes: &'a [u8]) -> Result<&'a str> {
    // Older vault entries were saved as printable ASCII tokens or logins.
    // Reject NULs, non-ASCII, whitespace and malformed binary headers.
    ensure!(
        (1..=LIMIT).contains(&bytes.len()) && bytes.iter().all(u8::is_ascii_graphic),
        "Invalid credential data"
    );
    let text = std::str::from_utf8(bytes)?;
    ensure!(
        key != "active" || valid_login(text),
        "Invalid saved account"
    );
    Ok(text)
}

pub(crate) fn seal(key: &str, value: &str) -> Result<Vec<u8>> {
    let context = entropy(key)?;
    checked_text(key, value.as_bytes())?;
    let output = transform(&context, value.as_bytes(), true)?;
    let payload = output.bytes()?;
    ensure!(
        HEADER + payload.len() <= LIMIT,
        "Protected credential exceeds the Windows size limit"
    );
    let mut result = Vec::with_capacity(HEADER + payload.len());
    result.extend_from_slice(PREFIX);
    result.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    result.extend_from_slice(payload);
    Ok(result)
}

pub(crate) fn unseal(key: &str, blob: &[u8]) -> Result<String> {
    let context = entropy(key)?;
    ensure!((1..=LIMIT).contains(&blob.len()), "Invalid credential length");
    if blob[0] != 0 {
        return Ok(checked_text(key, blob)?.to_owned());
    }
    // Never retry binary or unsupported versions as legacy credentials.
    ensure!(
        blob.len() > HEADER && blob.starts_with(PREFIX),
        "Unsupported protected credential"
    );
    let size = u16::from_le_bytes(blob[PREFIX.len()..HEADER].try_into()?) as usize;
    let payload = &blob[HEADER..];
    ensure!(payload.len() == size, "Invalid protected credential length");
    let output = transform(&context, payload, false)?;
    Ok(checked_text(key, output.bytes()?)?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "account/Example";
    const SAMPLE: &str = "fictional-token-for-memory-only-tests";

    #[test]
    fn windows_roundtrip_is_bound_to_account_and_purpose() -> Result<()> {
        let blob = seal(KEY, SAMPLE)?;
        assert!(blob.starts_with(PREFIX));
        assert!(blob.len() <= LIMIT);
        assert!(!blob.windows(SAMPLE.len()).any(|w| w == SAMPLE.as_bytes()));
        assert!(unseal("account/example", &blob)? == SAMPLE);
        assert!(unseal("active", &seal("active", "Example")?)? == "Example");
        for wrong in ["account/Other", "active"] {
            let err = unseal(wrong, &blob).err().expect("unexpected access");
            assert!(!format!("{err:#}").contains(SAMPLE));
        }
        Ok(())
    }

    #[test]
    fn damaged_or_unknown_binary_data_never_falls_back_to_text() -> Result<()> {
        let blob = seal(KEY, SAMPLE)?;
        for index in [0, PREFIX.len() - 1, HEADER - 1, blob.len() - 1] {
            let mut damaged = blob.clone();
            damaged[index] ^= 1;
            assert!(unseal(KEY, &damaged).is_err());
        }
        assert!(unseal(KEY, &blob[..blob.len() - 1]).is_err());
        assert!(unseal(KEY, PREFIX).is_err());
        Ok(())
    }

    #[test]
    fn old_printable_records_and_windows_limits() -> Result<()> {
        assert!(unseal(KEY, SAMPLE.as_bytes())? == SAMPLE);
        assert!(unseal("active", b"old-user")? == "old-user");
        assert!(unseal("active", b"../old").is_err());
        assert!(unseal(KEY, b"").is_err());
        assert!(unseal(KEY, b"old\0value").is_err());
        assert!(unseal(KEY, &[0xff; 20]).is_err());
        assert!(unseal(KEY, &[b'x'; LIMIT + 1]).is_err());
        assert!(seal(KEY, &"x".repeat(LIMIT)).is_err());
        assert!(seal(KEY, "bad\nvalue").is_err());
        Ok(())
    }
}
