use std::path::PathBuf;

use anyhow::Result;
use clap::Subcommand;
use deviceforge_core::{format_bytes, ConsoleReporter};
use deviceforge_fastboot::FastbootDevice;
use deviceforge_operations::{plan_flash, EraseRequest, FlashRequest};
use deviceforge_security::Confirmation;

use crate::app::App;
use crate::output::truncate;

#[derive(Debug, Subcommand)]
pub enum FastbootCommand {
    /// List fastboot devices
    Devices,
    /// Read a bootloader variable
    Getvar {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        var: String,
    },
    /// Flash an image into a partition (destructive)
    Flash {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        partition: String,
        image: PathBuf,
    },
    /// Erase a partition (destructive)
    Erase {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        partition: String,
    },
    /// Reboot the device
    Reboot {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        /// bootloader, recovery, fastbootd, ...
        target: Option<String>,
    },
    /// Send an OEM command (treated as destructive)
    Oem {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

pub fn run(app: &App, command: FastbootCommand) -> Result<()> {
    let reporter = ConsoleReporter;

    match command {
        FastbootCommand::Devices => devices(app),
        FastbootCommand::Getvar { serial, var } => {
            let mut device = FastbootDevice::open_with_timeout(serial.as_deref(), app.timeout)?;
            let value = device.fastboot().getvar(&var, &reporter)?;
            if app.json {
                println!("{}", serde_json::json!({ "variable": var, "value": value }));
            } else {
                println!("{var}: {value}");
            }
            Ok(())
        }
        FastbootCommand::Flash {
            serial,
            partition,
            image,
        } => {
            let plan = plan_flash(&partition, &image)?;
            if !app.json {
                println!(
                    "Image: {} ({}, {})",
                    plan.image.display(),
                    format_bytes(plan.size),
                    plan.sha256.as_deref().unwrap_or("SHA-256 unavailable")
                );
            }
            let confirmation = app.confirm("FLASH", &partition)?;
            let service = app.flash_service(&reporter);
            let outcome = service.flash(FlashRequest {
                serial,
                plan,
                confirmation,
            })?;
            if app.json {
                println!("{}", serde_json::to_string_pretty(&outcome)?);
            } else if outcome.executed {
                println!(
                    "OK: {} flashed ({}).",
                    outcome.partition,
                    format_bytes(outcome.size)
                );
            } else {
                println!(
                    "dry-run: would flash {} into {}.",
                    outcome.image.display(),
                    outcome.partition
                );
            }
            Ok(())
        }
        FastbootCommand::Erase { serial, partition } => {
            let confirmation = app.confirm("ERASE", &partition)?;
            let service = app.flash_service(&reporter);
            let outcome = service.erase(EraseRequest {
                serial,
                partition,
                confirmation,
            })?;
            if app.json {
                println!("{}", serde_json::to_string_pretty(&outcome)?);
            } else if outcome.executed {
                println!("OK: partition {} erased.", outcome.partition);
            } else {
                println!("dry-run: would erase partition {}.", outcome.partition);
            }
            Ok(())
        }
        FastbootCommand::Reboot { serial, target } => {
            if app.dry_run {
                println!(
                    "dry-run: reboot fastboot device{}",
                    target
                        .as_deref()
                        .map(|target| format!(" ({target})"))
                        .unwrap_or_default()
                );
                return Ok(());
            }
            let mut device = FastbootDevice::open_with_timeout(serial.as_deref(), app.timeout)?;
            device.fastboot().reboot(target.as_deref(), &reporter)?;
            println!(
                "Reboot sent{}.",
                target
                    .as_deref()
                    .filter(|target| !target.is_empty())
                    .map(|target| format!(" ({target})"))
                    .unwrap_or_default()
            );
            Ok(())
        }
        FastbootCommand::Oem { serial, args } => {
            if app.dry_run {
                println!("dry-run: fastboot oem {}", args.join(" "));
                return Ok(());
            }
            let confirmation = app.confirm("OEM", &args.join(" "))?;
            if confirmation == Confirmation::Missing {
                return Err(deviceforge_core::Error::ConfirmationRequired(
                    "OEM commands can modify or erase a device".into(),
                )
                .into());
            }
            let mut device = FastbootDevice::open_with_timeout(serial.as_deref(), app.timeout)?;
            let response = device.fastboot().oem(&args, &reporter)?;
            if response.is_empty() {
                println!("OK.");
            } else {
                println!("{response}");
            }
            Ok(())
        }
    }
}

fn devices(app: &App) -> Result<()> {
    let targets = deviceforge_fastboot::list()?;
    if app.json {
        println!("{}", serde_json::to_string_pretty(&targets)?);
        return Ok(());
    }

    if targets.is_empty() {
        println!("No fastboot devices.");
        println!(
            "Reboot to bootloader (`adb reboot bootloader`) and check the cable. On Windows, the fastboot interface must be bound to WinUSB."
        );
        return Ok(());
    }

    println!(
        "{:<28}  {:<9}  {:<9}  PRODUCT",
        "SERIAL", "USB ID", "BUS:ADDR"
    );
    println!("{}", "-".repeat(78));
    for target in &targets {
        println!(
            "{:<28}  {:<9}  {:<9}  {}",
            truncate(target.serial.as_deref().unwrap_or("(no serial)"), 28),
            target.usb_id(),
            target.location,
            truncate(target.product.as_deref().unwrap_or("—"), 30),
        );
    }
    Ok(())
}
