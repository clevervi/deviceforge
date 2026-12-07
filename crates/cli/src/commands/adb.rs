use std::path::PathBuf;

use anyhow::{bail, Result};
use clap::Subcommand;
use deviceforge_adb::{AdbClient, AdbDevice};
use deviceforge_core::ConsoleReporter;
use deviceforge_diagnostics::read_adb_device_info;

use crate::app::App;
use crate::output::truncate;

#[derive(Debug, Subcommand)]
pub enum AdbCommand {
    /// List devices reported by the ADB server
    Devices,
    /// Show the ADB server version
    Version,
    /// Connect a TCP ADB device through the local server
    Connect { address: String },
    /// Disconnect a TCP ADB device through the local server
    Disconnect { address: String },
    /// Read build and SoC properties from an authorized device
    Info {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
    },
    /// Execute a shell command
    Shell {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Copy a local file to the device
    Push {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        local: PathBuf,
        remote: String,
    },
    /// Copy a file from the device to the local machine
    Pull {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        remote: String,
        local: PathBuf,
    },
    /// Reboot the device
    Reboot {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
        /// bootloader, recovery, sideload, fastbootd, ...
        target: Option<String>,
    },
}

pub fn run(app: &App, command: AdbCommand) -> Result<()> {
    let client = AdbClient::connect()?.with_timeout(app.timeout);

    match command {
        AdbCommand::Devices => devices(app, &client),
        AdbCommand::Version => version(app, &client),
        AdbCommand::Connect { address } => {
            if app.dry_run {
                println!("dry-run: connect ADB endpoint {address}");
                return Ok(());
            }
            let message = client.connect_to(&address)?;
            println!("{message}");
            Ok(())
        }
        AdbCommand::Disconnect { address } => {
            if app.dry_run {
                println!("dry-run: disconnect ADB endpoint {address}");
                return Ok(());
            }
            client.disconnect(&address)?;
            println!("Disconnected {address}.");
            Ok(())
        }
        AdbCommand::Info { serial } => info(app, &client, serial),
        AdbCommand::Shell { serial, command } => {
            let serial = pick_serial(&client, serial)?;
            let command = command.join(" ");
            if command.trim().is_empty() {
                bail!("shell command is empty");
            }
            if app.dry_run {
                println!("dry-run: shell {command} on {serial}");
                return Ok(());
            }
            let output = client.shell(&serial, &command)?;
            print!("{}", output.stdout);
            eprint!("{}", output.stderr);
            if let Some(code) = output.exit_code {
                if code != 0 {
                    eprintln!("(exit code {code})");
                }
            }
            Ok(())
        }
        AdbCommand::Push {
            serial,
            local,
            remote,
        } => {
            let serial = pick_serial(&client, serial)?;
            if app.dry_run {
                println!(
                    "dry-run: push {} -> {} on {serial}",
                    local.display(),
                    remote
                );
                return Ok(());
            }
            let reporter = ConsoleReporter;
            client.push(&serial, &local, &remote, &reporter)?;
            println!("OK: {} -> {remote}", local.display());
            Ok(())
        }
        AdbCommand::Pull {
            serial,
            remote,
            local,
        } => {
            let serial = pick_serial(&client, serial)?;
            let reporter = ConsoleReporter;
            client.pull(&serial, &remote, &local, &reporter)?;
            println!("OK: {remote} -> {}", local.display());
            Ok(())
        }
        AdbCommand::Reboot { serial, target } => {
            let serial = pick_serial(&client, serial)?;
            if app.dry_run {
                println!(
                    "dry-run: reboot {serial}{}",
                    target
                        .as_deref()
                        .map(|target| format!(" ({target})"))
                        .unwrap_or_default()
                );
                return Ok(());
            }
            client.reboot(&serial, target.as_deref())?;
            println!(
                "Reboot sent to {serial}{}.",
                target
                    .as_deref()
                    .filter(|target| !target.is_empty())
                    .map(|target| format!(" ({target})"))
                    .unwrap_or_default()
            );
            Ok(())
        }
    }
}

fn devices(app: &App, client: &AdbClient) -> Result<()> {
    let devices = client.devices()?;
    if app.json {
        println!("{}", serde_json::to_string_pretty(&devices)?);
        return Ok(());
    }

    if devices.is_empty() {
        println!("No ADB devices.");
        println!("Connect the device, enable USB debugging, and authorize the RSA fingerprint.");
        return Ok(());
    }

    println!(
        "{:<28}  {:<10}  {:<20}  {:<18}  TRANSPORT",
        "SERIAL", "STATE", "MODEL", "PRODUCT"
    );
    println!("{}", "-".repeat(94));
    for device in &devices {
        println!(
            "{:<28}  {:<10}  {:<20}  {:<18}  {}",
            truncate(&device.serial, 28),
            truncate(&device.state, 10),
            truncate(device.model.as_deref().unwrap_or("—"), 20),
            truncate(device.product.as_deref().unwrap_or("—"), 18),
            device.transport_id.as_deref().unwrap_or("—"),
        );
    }
    Ok(())
}

fn version(app: &App, client: &AdbClient) -> Result<()> {
    let version = client.version()?;
    if app.json {
        println!("{}", serde_json::json!({ "version": version }));
    } else {
        println!("ADB server version {version} (protocol 0x{version:04x})");
    }
    Ok(())
}

fn info(app: &App, client: &AdbClient, serial: Option<String>) -> Result<()> {
    let serial = pick_serial(client, serial)?;
    let info = read_adb_device_info(client, &serial)?;

    if app.json {
        println!("{}", serde_json::to_string_pretty(&info)?);
        return Ok(());
    }

    let rows = [
        ("ADB serial", Some(info.serial.clone())),
        ("Manufacturer", info.manufacturer.clone()),
        ("Model", info.model.clone()),
        ("Device", info.device.clone()),
        ("Product", info.product.clone()),
        ("Android", info.android.clone()),
        ("SDK", info.sdk.clone()),
        ("ABI", info.abi.clone()),
        ("SoC", info.soc()),
        ("Board", info.board.clone()),
        ("Hardware", info.hardware.clone()),
        ("Bootloader", info.bootloader.clone()),
        ("Build", info.build.clone()),
        ("Security patch", info.security_patch.clone()),
    ];
    let width = rows
        .iter()
        .map(|(label, _)| label.chars().count())
        .max()
        .unwrap_or(0);
    for (label, value) in rows {
        println!(
            "{label:<width$}  {}",
            value.unwrap_or_else(|| "—".to_string())
        );
    }
    Ok(())
}

fn pick_serial(client: &AdbClient, requested: Option<String>) -> Result<String> {
    if let Some(serial) = requested {
        return Ok(serial);
    }

    let devices = client.devices()?;
    let online: Vec<&AdbDevice> = devices
        .iter()
        .filter(|device| device.state == "device")
        .collect();

    match online.len() {
        1 => Ok(online[0].serial.clone()),
        0 => {
            let states = devices
                .iter()
                .map(|device| format!("{} [{}]", device.serial, device.state))
                .collect::<Vec<_>>()
                .join(", ");
            if states.is_empty() {
                bail!("no ADB devices connected");
            }
            bail!("no ADB device is in state 'device' (found: {states}); authorize USB debugging");
        }
        _ => {
            let serials = online
                .iter()
                .map(|device| device.serial.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            bail!("multiple ADB devices; use --serial. Available: {serials}");
        }
    }
}
