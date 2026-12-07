use std::collections::BTreeSet;

use anyhow::{bail, Result};
use clap::Subcommand;
use deviceforge_discovery::Severity;

use crate::app::App;
use crate::output::truncate;

#[derive(Debug, Subcommand)]
pub enum DbCommand {
    /// Validate the loaded database
    Validate,
    /// List vendors and profiles
    List,
    /// Show configuration and overlay paths
    Path,
}

pub fn run(app: &App, command: DbCommand) -> Result<()> {
    match command {
        DbCommand::Validate => validate(app),
        DbCommand::List => list(app),
        DbCommand::Path => path(app),
    }
}

fn validate(app: &App) -> Result<()> {
    let issues = app.database.validate();
    let errors = issues
        .iter()
        .filter(|issue| issue.severity == Severity::Error)
        .count();
    let warnings = issues.len() - errors;
    let stats = app.database.stats();

    if app.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "valid": errors == 0,
                "issues": issues,
                "errors": errors,
                "warnings": warnings,
                "stats": stats,
            }))?
        );
    } else if issues.is_empty() {
        println!("Device database is valid.");
    } else {
        for issue in &issues {
            println!("[{}] {}", issue.severity, issue.message);
        }
    }

    if !app.json {
        println!(
            "\n{} vendor(s), {} profile(s), {} USB rule(s): {} error(s), {} warning(s).",
            stats.vendors, stats.profiles, stats.usb_rules, errors, warnings
        );
    }

    if errors > 0 {
        bail!("device database has {errors} error(s)");
    }
    Ok(())
}

fn list(app: &App) -> Result<()> {
    for vendor in &app.database.vendors {
        println!("{} ({})", vendor.name, vendor.id);
        for profile in &vendor.devices {
            let modes: BTreeSet<String> = profile
                .usb
                .iter()
                .flat_map(|rule| rule.modes.iter().map(ToString::to_string))
                .collect();
            println!(
                "  {:<30}  {:<46}  {}",
                truncate(&profile.id, 30),
                truncate(&profile.name, 46),
                modes.into_iter().collect::<Vec<_>>().join(",")
            );
        }
    }

    let stats = app.database.stats();
    println!(
        "\n{} vendor(s), {} profile(s), {} USB rule(s).",
        stats.vendors, stats.profiles, stats.usb_rules
    );
    Ok(())
}

fn path(app: &App) -> Result<()> {
    let overlay = app.config_dir.join("devices.d");
    println!("Embedded database: data/devices.toml (compiled into the binary)");
    println!("Configuration:     {}", app.config_dir.display());
    println!("Overlays:          {}", overlay.display());

    if overlay.is_dir() {
        let mut files: Vec<_> = std::fs::read_dir(&overlay)?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("toml"))
            })
            .collect();
        files.sort();
        if files.is_empty() {
            println!("  (no TOML overlays yet)");
        } else {
            for file in files {
                println!("  {}", file.display());
            }
        }
    } else {
        println!("  (directory does not exist yet)");
    }
    Ok(())
}
