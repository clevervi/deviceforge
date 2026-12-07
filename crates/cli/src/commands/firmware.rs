use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use deviceforge_core::{firmware, format_bytes};

use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum FirmwareCommand {
    /// Show detected type, size, and SHA-256
    Info { file: PathBuf },
    /// Verify a SHA-256 digest
    Verify { file: PathBuf, sha256: String },
}

pub fn run(app: &App, command: FirmwareCommand) -> Result<()> {
    match command {
        FirmwareCommand::Info { file } => {
            let info = firmware::inspect(&file, true)
                .with_context(|| format!("could not inspect {}", file.display()))?;
            if app.json {
                println!("{}", serde_json::to_string_pretty(&info)?);
            } else {
                println!("File:    {}", info.path.display());
                println!("Size:    {}", format_bytes(info.size));
                println!("Type:    {}", info.kind);
                if let Some(hash) = info.sha256 {
                    println!("SHA-256: {hash}");
                }
            }
            Ok(())
        }
        FirmwareCommand::Verify { file, sha256 } => {
            let expected: String = sha256
                .chars()
                .filter(|character| character.is_ascii_hexdigit())
                .map(|character| character.to_ascii_lowercase())
                .collect();
            if expected.len() != 64 {
                bail!("SHA-256 must contain 64 hexadecimal characters");
            }

            let info = firmware::inspect(&file, true)
                .with_context(|| format!("could not inspect {}", file.display()))?;
            let actual = info.sha256.unwrap_or_default();
            if actual == expected {
                if app.json {
                    println!(
                        "{}",
                        serde_json::json!({ "valid": true, "file": file, "sha256": actual })
                    );
                } else {
                    println!("OK: {} matches the expected SHA-256.", file.display());
                }
                Ok(())
            } else {
                if app.json {
                    println!(
                        "{}",
                        serde_json::json!({ "valid": false, "expected": expected, "actual": actual })
                    );
                } else {
                    println!("expected: {expected}");
                    println!("actual:   {actual}");
                }
                bail!("SHA-256 mismatch")
            }
        }
    }
}
