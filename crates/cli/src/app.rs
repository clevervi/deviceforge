use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use deviceforge_core::ProtocolRegistry;
use deviceforge_discovery::{default_registry, DeviceDatabase};
use deviceforge_operations::FlashService;
use deviceforge_security::{confirmation_token, Confirmation};

pub struct App {
    pub database: DeviceDatabase,
    pub registry: ProtocolRegistry,
    pub config_dir: PathBuf,
    pub json: bool,
    pub timeout: Duration,
    pub yes: bool,
    pub dry_run: bool,
}

impl App {
    pub fn load(
        extra_db: &[PathBuf],
        json: bool,
        timeout: Duration,
        yes: bool,
        dry_run: bool,
    ) -> Result<Self> {
        let config_dir = config_dir();
        let overlay = config_dir.join("devices.d");
        let mut database = DeviceDatabase::load_with_overlay(Some(&overlay))
            .context("could not load the device database")?;

        for path in extra_db {
            let extra = DeviceDatabase::from_path(path)
                .with_context(|| format!("could not load {}", path.display()))?;
            database.merge(extra);
        }

        Ok(Self {
            database,
            registry: default_registry(),
            config_dir,
            json,
            timeout,
            yes,
            dry_run,
        })
    }

    #[must_use]
    pub fn flash_service<'a>(
        &self,
        reporter: &'a dyn deviceforge_core::Reporter,
    ) -> FlashService<'a> {
        FlashService::new(deviceforge_security::Policy::new(self.dry_run), reporter)
    }

    /// Asks for the exact confirmation token unless `--yes` or `--dry-run` was
    /// supplied. Non-interactive sessions return `Missing`, letting the
    /// security policy produce a precise error.
    pub fn confirm(&self, action: &str, target: &str) -> Result<Confirmation> {
        if self.dry_run {
            return Ok(Confirmation::Missing);
        }
        if self.yes {
            eprintln!(
                "warning: destructive operation '{action} {target}' authorized by --yes; \
                 you are responsible for verifying ownership and authorization"
            );
            return Ok(Confirmation::Explicit);
        }

        let stdin = io::stdin();
        if !stdin.is_terminal() {
            eprintln!(
                "refusing non-interactive destructive operation; verify authorization and pass --yes"
            );
            return Ok(Confirmation::Missing);
        }

        let token = confirmation_token(action, target);
        eprintln!("This operation can modify or destroy device data.");
        eprintln!("Type exactly '{token}' to continue:");
        eprint!("> ");
        io::stderr().flush()?;

        let mut line = String::new();
        stdin.read_line(&mut line)?;
        if line.trim() == token {
            Ok(Confirmation::Explicit)
        } else {
            bail!("confirmation token did not match");
        }
    }
}

/// Platform-native configuration directory without a path-helper dependency.
#[must_use]
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("deviceforge")
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/deviceforge")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
            PathBuf::from(path).join("deviceforge")
        } else {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config/deviceforge")
        }
    }
}
