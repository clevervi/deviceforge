use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use deviceforge_core::{Error, LogLevel, Progress, Reporter, Result};

use super::client::AdbClient;

const CHUNK_SIZE: usize = 64 * 1024;
const MAX_SYNC_PAYLOAD: usize = 16 * 1024 * 1024;

pub(crate) fn push(
    client: &AdbClient,
    serial: &str,
    local: &Path,
    remote: &str,
    reporter: &dyn Reporter,
) -> Result<()> {
    let metadata = fs::metadata(local).map_err(|source| Error::File {
        path: local.to_path_buf(),
        source,
    })?;
    if !metadata.is_file() {
        return Err(Error::InvalidInput(format!(
            "{} is not a regular file",
            local.display()
        )));
    }

    let remote = remote_path(local, remote);
    let mut stream = client.open_sync(serial)?;
    send_sync_path(&mut stream, b"SEND", &remote)?;

    let mut file = File::open(local).map_err(|source| Error::File {
        path: local.to_path_buf(),
        source,
    })?;
    let total = metadata.len();
    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut sent = 0u64;

    reporter.log(
        LogLevel::Info,
        &format!("sending {} -> {remote}", local.display()),
    );

    loop {
        if reporter.is_cancelled() {
            return Err(Error::Cancelled("ADB push cancelled".into()));
        }
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        stream.write_all(b"DATA")?;
        stream.write_all(&(read as u32).to_le_bytes())?;
        stream.write_all(&buffer[..read])?;
        sent += read as u64;
        reporter.progress(&Progress::new("Uploading file", sent, Some(total)));
    }

    let mtime = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u32;
    stream.write_all(b"DONE")?;
    stream.write_all(&mtime.to_le_bytes())?;
    stream.flush()?;

    read_sync_status(&mut stream)?;
    Ok(())
}

pub(crate) fn pull(
    client: &AdbClient,
    serial: &str,
    remote: &str,
    local: &Path,
    reporter: &dyn Reporter,
) -> Result<()> {
    if remote.trim().is_empty() {
        return Err(Error::InvalidInput("remote path cannot be empty".into()));
    }

    let local = local_path(local, remote);
    if let Some(parent) = local.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let mut file = File::create(&local).map_err(|source| Error::File {
        path: local.clone(),
        source,
    })?;
    let mut stream = client.open_sync(serial)?;
    send_sync_path(&mut stream, b"RECV", remote)?;

    reporter.log(
        LogLevel::Info,
        &format!("receiving {remote} -> {}", local.display()),
    );

    let mut downloaded = 0u64;
    loop {
        if reporter.is_cancelled() {
            return Err(Error::Cancelled("ADB pull cancelled".into()));
        }
        let mut id = [0u8; 4];
        stream.read_exact(&mut id)?;
        match &id {
            b"DATA" => {
                let length = read_u32(&mut stream)? as usize;
                if length > MAX_SYNC_PAYLOAD {
                    return Err(Error::Protocol(format!(
                        "sync block of {length} bytes exceeds the limit"
                    )));
                }
                let mut data = vec![0u8; length];
                stream.read_exact(&mut data)?;
                file.write_all(&data)?;
                downloaded += length as u64;
                reporter.progress(&Progress::new("Downloading file", downloaded, None));
            }
            b"DONE" => break,
            b"FAIL" => {
                let message = read_sync_message(&mut stream)
                    .unwrap_or_else(|_| "failure without details".to_string());
                return Err(Error::Transport(format!("ADB pull: {message}")));
            }
            _ => {
                return Err(Error::Protocol(format!(
                    "unknown sync response: {:?}",
                    String::from_utf8_lossy(&id)
                )))
            }
        }
    }

    file.flush()?;
    if downloaded > 0 {
        reporter.finish_progress();
    }
    reporter.log(
        LogLevel::Info,
        &format!(
            "downloaded {} to {}",
            deviceforge_core::format_bytes(downloaded),
            local.display()
        ),
    );
    Ok(())
}

fn send_sync_path(stream: &mut TcpStream, id: &[u8; 4], path: &str) -> Result<()> {
    let bytes = path.as_bytes();
    if path.is_empty() || bytes.len() > u32::MAX as usize {
        return Err(Error::InvalidInput(format!("invalid sync path: {path:?}")));
    }
    stream.write_all(id)?;
    stream.write_all(&(bytes.len() as u32).to_le_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()?;
    Ok(())
}

fn read_sync_status(stream: &mut TcpStream) -> Result<()> {
    let mut id = [0u8; 4];
    stream.read_exact(&mut id)?;
    match &id {
        b"OKAY" | b"DONE" => {
            let _ = read_optional_u32(stream);
            Ok(())
        }
        b"FAIL" => {
            let message =
                read_sync_message(stream).unwrap_or_else(|_| "failure without details".into());
            Err(Error::Transport(format!("ADB push: {message}")))
        }
        _ => Err(Error::Protocol(format!(
            "unknown sync response: {:?}",
            String::from_utf8_lossy(&id)
        ))),
    }
}

fn read_sync_message(stream: &mut TcpStream) -> Result<String> {
    let length = read_u32(stream)? as usize;
    if length > MAX_SYNC_PAYLOAD {
        return Err(Error::Protocol(format!(
            "sync message of {length} bytes exceeds the limit"
        )));
    }
    let mut data = vec![0u8; length];
    stream.read_exact(&mut data)?;
    Ok(String::from_utf8_lossy(&data).to_string())
}

fn read_u32(stream: &mut TcpStream) -> Result<u32> {
    let mut bytes = [0u8; 4];
    stream.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_optional_u32(stream: &mut TcpStream) -> Option<u32> {
    let previous = stream.read_timeout().ok().flatten();
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let mut bytes = [0u8; 4];
    let result = stream
        .read_exact(&mut bytes)
        .ok()
        .map(|_| u32::from_le_bytes(bytes));
    let _ = stream.set_read_timeout(previous);
    result
}

fn remote_path(local: &Path, remote: &str) -> String {
    if remote.is_empty() {
        let name = local
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        return format!("/{name}");
    }
    if remote.ends_with('/') {
        let name = local
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        return format!("{remote}{name}");
    }
    remote.to_string()
}

fn local_path(local: &Path, remote: &str) -> PathBuf {
    let treat_as_directory =
        local.is_dir() || local.to_string_lossy().ends_with(std::path::MAIN_SEPARATOR);
    if treat_as_directory {
        let name = remote
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("file");
        local.join(name)
    } else {
        local.to_path_buf()
    }
}
