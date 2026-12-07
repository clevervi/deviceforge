mod app;
mod commands;
mod output;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

use app::App;
use commands::{adb, db, detect, doctor, edl, evidence, fastboot, firmware, mtk, protocols};

#[derive(Debug, Parser)]
#[command(
    name = "deviceforge",
    version,
    about = "Open toolkit for mobile device discovery, diagnostics, and maintenance",
    long_about = "DeviceForge detects Android and Apple devices, identifies their USB interfaces, \
negotiates supported protocols, and exposes bounded maintenance operations.\n\n\
Use only on devices you own or are explicitly authorized to service. DeviceForge does not \
implement FRP/Activation Lock bypass, IMEI modification, stolen-device workflows, or license \
circumvention. Destructive operations require explicit confirmation."
)]
struct Cli {
    /// Additional device database file (repeatable)
    #[arg(long = "db", global = true, value_name = "FILE")]
    db: Vec<PathBuf>,

    /// Emit JSON where supported
    #[arg(long, global = true)]
    json: bool,

    /// Enable debug logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// I/O timeout in seconds
    #[arg(long, global = true, default_value_t = 120, value_name = "SECONDS")]
    timeout: u64,

    /// Explicitly confirm destructive operations (authorization assertion)
    #[arg(long, global = true)]
    yes: bool,

    /// Validate and report destructive operations without executing them
    #[arg(long, global = true)]
    dry_run: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Discover USB devices, database matches, and protocol probes
    Detect,
    /// List protocol implementations, capabilities, and limitations
    Protocols,
    /// Check USB access, ADB, database, and permissions
    Doctor,
    /// Collect a sanitized JSON report for hardware validation
    Evidence {
        /// Write the report to a file instead of stdout
        #[arg(long, value_name = "FILE")]
        output: Option<PathBuf>,
    },
    /// Inspect and validate the device database
    Db {
        #[command(subcommand)]
        command: db::DbCommand,
    },
    /// ADB operations through the official local server
    Adb {
        #[command(subcommand)]
        command: adb::AdbCommand,
    },
    /// Native fastboot operations
    Fastboot {
        #[command(subcommand)]
        command: fastboot::FastbootCommand,
    },
    /// Inspect firmware images
    Firmware {
        #[command(subcommand)]
        command: firmware::FirmwareCommand,
    },
    /// MediaTek BROM handshake (experimental)
    Mtk {
        #[command(subcommand)]
        command: mtk::MtkCommand,
    },
    /// Qualcomm EDL / Sahara negotiation (experimental)
    Edl {
        #[command(subcommand)]
        command: edl::EdlCommand,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let app = App::load(
        &cli.db,
        cli.json,
        std::time::Duration::from_secs(cli.timeout.max(1)),
        cli.yes,
        cli.dry_run,
    )?;

    match cli.command {
        Command::Detect => detect::run(&app),
        Command::Protocols => protocols::run(&app),
        Command::Doctor => doctor::run(&app),
        Command::Evidence { output } => evidence::run(&app, output),
        Command::Db { command } => db::run(&app, command),
        Command::Adb { command } => adb::run(&app, command),
        Command::Fastboot { command } => fastboot::run(&app, command),
        Command::Firmware { command } => firmware::run(&app, command),
        Command::Mtk { command } => mtk::run(&app, command),
        Command::Edl { command } => edl::run(&app, command),
    }
}

fn init_tracing(verbose: bool) {
    let level = if verbose { "debug" } else { "warn" };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new(format!(
            "deviceforge_core={level},deviceforge_db={level},deviceforge_discovery={level},\
             deviceforge_transports={level},deviceforge_adb={level},deviceforge_fastboot={level},\
             deviceforge_mtk={level},deviceforge_qualcomm={level},deviceforge_cli={level}"
        ))
    });
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .without_time()
        .try_init();
}
