//! Maintenance operations with explicit risk handling.
//!
//! Only fastboot flash/erase are exposed here. MTK, Qualcomm, Samsung, and
//! Apple do not have write operations in this release.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::Duration;

use deviceforge_core::{firmware, format_bytes, Error, Reporter, Result};
use deviceforge_fastboot::{validate_partition_name, FastbootDevice};
use deviceforge_security::{Confirmation, Execution, Policy, Risk};
use serde::Serialize;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize)]
pub struct FlashPlan {
    pub partition: String,
    pub image: PathBuf,
    pub size: u64,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FlashRequest {
    pub serial: Option<String>,
    pub plan: FlashPlan,
    pub confirmation: Confirmation,
}

#[derive(Debug, Clone)]
pub struct EraseRequest {
    pub serial: Option<String>,
    pub partition: String,
    pub confirmation: Confirmation,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlashOutcome {
    pub partition: String,
    pub image: PathBuf,
    pub size: u64,
    pub sha256: Option<String>,
    pub executed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EraseOutcome {
    pub partition: String,
    pub executed: bool,
}

/// Inspects the image and validates the partition before any confirmation
/// prompt or device I/O.
pub fn plan_flash(partition: &str, image: impl AsRef<Path>) -> Result<FlashPlan> {
    validate_partition_name(partition)?;
    let image = image.as_ref();
    let info = firmware::inspect(image, true)?;
    Ok(FlashPlan {
        partition: partition.to_string(),
        image: image.to_path_buf(),
        size: info.size,
        sha256: info.sha256,
    })
}

pub struct FlashService<'a> {
    policy: Policy,
    reporter: &'a dyn Reporter,
}

impl<'a> FlashService<'a> {
    #[must_use]
    pub fn new(policy: Policy, reporter: &'a dyn Reporter) -> Self {
        Self { policy, reporter }
    }

    pub fn flash(&self, request: FlashRequest) -> Result<FlashOutcome> {
        let execution = self
            .policy
            .authorize(Risk::Destructive, request.confirmation)?;
        let plan = request.plan;

        if execution == Execution::DryRun {
            return Ok(FlashOutcome {
                partition: plan.partition,
                image: plan.image,
                size: plan.size,
                sha256: plan.sha256,
                executed: false,
            });
        }

        let mut device =
            FastbootDevice::open_with_timeout(request.serial.as_deref(), DEFAULT_TIMEOUT)?;
        let fastboot = device.fastboot();

        if let Some(max) = fastboot.max_download_size(self.reporter)? {
            if plan.size > max {
                return Err(Error::InvalidInput(format!(
                    "image is {}, but the bootloader accepts at most {} per download; use a sparse image or split the flash",
                    format_bytes(plan.size),
                    format_bytes(max)
                )));
            }
        }

        let mut file = File::open(&plan.image)?;
        fastboot.flash_reader(&plan.partition, &mut file, plan.size, self.reporter)?;

        Ok(FlashOutcome {
            partition: plan.partition,
            image: plan.image,
            size: plan.size,
            sha256: plan.sha256,
            executed: true,
        })
    }

    pub fn erase(&self, request: EraseRequest) -> Result<EraseOutcome> {
        validate_partition_name(&request.partition)?;
        let execution = self
            .policy
            .authorize(Risk::Destructive, request.confirmation)?;

        if execution == Execution::DryRun {
            return Ok(EraseOutcome {
                partition: request.partition,
                executed: false,
            });
        }

        let mut device =
            FastbootDevice::open_with_timeout(request.serial.as_deref(), DEFAULT_TIMEOUT)?;
        device.fastboot().erase(&request.partition, self.reporter)?;

        Ok(EraseOutcome {
            partition: request.partition,
            executed: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_core::NullReporter;
    use std::io::Write;

    fn image() -> tempfile::NamedTempFile {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"ANDROID!\0\0\0\0").unwrap();
        file.flush().unwrap();
        file
    }

    #[test]
    fn plan_inspects_and_validates() {
        let image = image();
        let plan = plan_flash("boot", image.path()).unwrap();
        assert_eq!(plan.partition, "boot");
        assert!(plan.sha256.is_some());
    }

    #[test]
    fn invalid_partition_is_rejected_during_planning() {
        let image = image();
        let error = plan_flash("boot; reboot", image.path()).unwrap_err();
        assert!(error.to_string().contains("invalid partition"));
    }

    #[test]
    fn missing_confirmation_is_rejected_before_device_io() {
        let image = image();
        let plan = plan_flash("boot", image.path()).unwrap();
        let service = FlashService::new(Policy::default(), &NullReporter);
        let error = service
            .flash(FlashRequest {
                serial: None,
                plan,
                confirmation: Confirmation::Missing,
            })
            .unwrap_err();
        assert!(matches!(error, Error::ConfirmationRequired(_)));
    }

    #[test]
    fn dry_run_does_not_open_a_device() {
        let image = image();
        let plan = plan_flash("boot", image.path()).unwrap();
        let service = FlashService::new(Policy::new(true), &NullReporter);
        let outcome = service
            .flash(FlashRequest {
                serial: None,
                plan,
                confirmation: Confirmation::Missing,
            })
            .unwrap();
        assert!(!outcome.executed);
        assert_eq!(outcome.partition, "boot");
    }

    #[test]
    fn missing_image_fails_before_confirmation_prompt() {
        let error = plan_flash("boot", "does-not-exist.img").unwrap_err();
        assert!(matches!(error, Error::File { .. }));
    }
}
