use anyhow::Result;
use deviceforge_adb::AdbClient;
use deviceforge_discovery::DiscoveryService;

use crate::app::App;
use crate::output::truncate;

pub fn run(app: &App) -> Result<()> {
    let devices = DiscoveryService::new(&app.database, &app.registry).scan()?;

    if app.json {
        println!("{}", serde_json::to_string_pretty(&devices)?);
        return Ok(());
    }

    if devices.is_empty() {
        println!("No USB devices detected.");
        println!(
            "Check the cable, the device mode, and USB permissions. On Windows, WinUSB must be bound to vendor-specific interfaces."
        );
        return Ok(());
    }

    println!(
        "{:<10}  {:<9}  {:<16}  {:<32}  {:<24}  PROTOCOLS",
        "BUS:ADDR", "USB ID", "MODES", "PROFILE", "PRODUCT"
    );
    println!("{}", "-".repeat(112));

    for device in &devices {
        let location = device.usb.location();
        let modes = if device.modes.is_empty() {
            "-".to_string()
        } else {
            device
                .modes
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        let profile = device
            .profile
            .as_ref()
            .map(|profile| profile.profile_name.as_str())
            .unwrap_or("—");
        let product = device.usb.label();
        let protocols = if device.protocols.is_empty() {
            "-".to_string()
        } else {
            device
                .protocols
                .iter()
                .map(|protocol| protocol.protocol.as_str())
                .collect::<Vec<_>>()
                .join(",")
        };

        println!(
            "{:<10}  {:<9}  {:<16}  {:<32}  {:<24}  {}",
            location,
            device.usb.usb_id(),
            truncate(&modes, 16),
            truncate(profile, 32),
            truncate(&product, 24),
            truncate(&protocols, 32),
        );
    }

    println!("\n{} USB device(s) detected.", devices.len());
    println!("Run `deviceforge protocols` to inspect capability and validation status.");

    if let Ok(client) = AdbClient::connect() {
        if let Ok(version) = client.version() {
            println!("ADB server: available (version {version}).");
        }
    }

    Ok(())
}
