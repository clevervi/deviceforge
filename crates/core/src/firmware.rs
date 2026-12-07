use std::fmt;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

/// Image format detected from the file header, never from the extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FirmwareKind {
    AndroidSparse,
    AndroidBoot,
    AndroidOtaPayload,
    Ext4,
    Gpt,
    Elf,
    Gzip,
    Tar,
    Zip,
    Raw,
}

impl fmt::Display for FirmwareKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::AndroidSparse => "Android sparse image",
            Self::AndroidBoot => "Android boot image",
            Self::AndroidOtaPayload => "Android OTA payload",
            Self::Ext4 => "ext4 filesystem",
            Self::Gpt => "GPT partition table",
            Self::Elf => "ELF binary",
            Self::Gzip => "gzip archive",
            Self::Tar => "tar archive",
            Self::Zip => "zip archive",
            Self::Raw => "unrecognised raw data",
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FirmwareInfo {
    pub path: PathBuf,
    pub size: u64,
    pub kind: FirmwareKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// Inspects an image without loading it into memory.
///
/// `compute_sha256` is explicit because hashing multi-gigabyte images is
/// expensive; callers decide whether they need it.
pub fn inspect(path: impl AsRef<Path>, compute_sha256: bool) -> Result<FirmwareInfo> {
    let path = path.as_ref();
    let metadata = std::fs::metadata(path).map_err(|source| Error::File {
        path: path.to_path_buf(),
        source,
    })?;
    if !metadata.is_file() {
        return Err(Error::InvalidInput(format!(
            "{} is not a regular file",
            path.display()
        )));
    }

    let mut file = File::open(path).map_err(|source| Error::File {
        path: path.to_path_buf(),
        source,
    })?;
    let mut header = [0u8; 4096];
    let read = file.read(&mut header)?;
    let kind = detect_kind(&header[..read]);

    let sha256 = if compute_sha256 {
        Some(sha256_file(path)?)
    } else {
        None
    };

    Ok(FirmwareInfo {
        path: path.to_path_buf(),
        size: metadata.len(),
        kind,
        sha256,
    })
}

fn detect_kind(header: &[u8]) -> FirmwareKind {
    if header.starts_with(&[0x3a, 0xff, 0x26, 0xed]) {
        return FirmwareKind::AndroidSparse;
    }
    if header.starts_with(b"ANDROID!") {
        return FirmwareKind::AndroidBoot;
    }
    if header.starts_with(b"CrAU") {
        return FirmwareKind::AndroidOtaPayload;
    }
    if header.starts_with(b"\x7fELF") {
        return FirmwareKind::Elf;
    }
    if header.starts_with(&[0x1f, 0x8b]) {
        return FirmwareKind::Gzip;
    }
    if header.starts_with(b"PK\x03\x04") {
        return FirmwareKind::Zip;
    }
    if header.len() >= 520 && &header[512..520] == b"EFI PART" {
        return FirmwareKind::Gpt;
    }
    if header.len() >= 1082 && header[1080..1082] == [0x53, 0xef] {
        return FirmwareKind::Ext4;
    }
    if header.len() >= 262 && &header[257..262] == b"ustar" {
        return FirmwareKind::Tar;
    }
    FirmwareKind::Raw
}

/// Hashes a file in streaming mode.
pub fn sha256_file(path: impl AsRef<Path>) -> Result<String> {
    let path = path.as_ref();
    let mut file = File::open(path).map_err(|source| Error::File {
        path: path.to_path_buf(),
        source,
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1024 * 1024];

    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(hex::encode(hasher.finalize()))
}

/// Verifies that a file has the expected size. Useful to reject truncated
/// downloads before touching a device.
pub fn ensure_size(path: impl AsRef<Path>, expected: u64) -> Result<()> {
    let path = path.as_ref();
    let mut file = File::open(path).map_err(|source| Error::File {
        path: path.to_path_buf(),
        source,
    })?;
    let actual = file.seek(SeekFrom::End(0))?;
    if actual != expected {
        return Err(Error::InvalidInput(format!(
            "{} is {} bytes, expected {}",
            path.display(),
            actual,
            expected
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temporary_file(name: &str, contents: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("deviceforge-{}-{name}", std::process::id()));
        let mut file = File::create(&path).unwrap();
        file.write_all(contents).unwrap();
        path
    }

    #[test]
    fn detects_android_boot_image() {
        let path = temporary_file("boot.img", b"ANDROID!\0\0\0\0");
        let info = inspect(&path, true).unwrap();
        assert_eq!(info.kind, FirmwareKind::AndroidBoot);
        assert!(info.sha256.is_some());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn detects_android_sparse_image() {
        let path = temporary_file("sparse.img", &[0x3a, 0xff, 0x26, 0xed, 1, 2, 3]);
        let info = inspect(&path, false).unwrap();
        assert_eq!(info.kind, FirmwareKind::AndroidSparse);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn detects_gpt_at_offset_512() {
        let mut data = vec![0u8; 1024];
        data[512..520].copy_from_slice(b"EFI PART");
        let path = temporary_file("disk.img", &data);
        assert_eq!(inspect(&path, false).unwrap().kind, FirmwareKind::Gpt);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_wrong_size() {
        let path = temporary_file("truncated.img", b"abc");
        assert!(ensure_size(&path, 4).is_err());
        assert!(ensure_size(&path, 3).is_ok());
        let _ = std::fs::remove_file(path);
    }
}
