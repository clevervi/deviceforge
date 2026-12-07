use anyhow::Result;

use crate::app::App;

pub fn run(app: &App) -> Result<()> {
    let report = deviceforge_diagnostics::doctor(&app.database, &app.config_dir);

    if app.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("DeviceForge {}", report.version);
    println!("System:        {} {}", report.os, report.arch);
    match report.usb_devices {
        Some(count) => println!("USB visible:   {count} device(s)"),
        None => println!(
            "USB visible:   unavailable ({})",
            report.usb_error.as_deref().unwrap_or("unknown error")
        ),
    }
    match report.adb.version {
        Some(version) => println!("ADB server:    available (version {version})"),
        None => println!(
            "ADB server:    unavailable ({})",
            report.adb.error.as_deref().unwrap_or("unknown error")
        ),
    }
    println!(
        "Database:      {} vendors, {} profiles, {} USB rules, {} errors",
        report.db.vendors, report.db.profiles, report.db.usb_rules, report.db_errors
    );
    println!(
        "Configuration: {} [{}]",
        report.config_dir,
        if report.config_writable {
            "writable"
        } else {
            "not writable"
        }
    );

    println!();
    #[cfg(windows)]
    println!(
        "Windows note: vendor-specific interfaces (fastboot, BROM, EDL) must be bound to WinUSB, for example with Zadig."
    );
    #[cfg(target_os = "linux")]
    println!(
        "Linux note: install narrow udev rules for your user; avoid running DeviceForge as root."
    );
    #[cfg(target_os = "macos")]
    println!(
        "macOS note: no driver installation is normally required; approve any system permission prompt."
    );
    println!(
        "Tip: if ADB is unavailable, run `adb start-server` and authorize USB debugging on the phone."
    );

    Ok(())
}
