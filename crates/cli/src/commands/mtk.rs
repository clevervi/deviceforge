use anyhow::Result;
use clap::Subcommand;
use deviceforge_mtk::BromDevice;

use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum MtkCommand {
    /// Perform the BROM 0xa0 -> 0x5a handshake
    Handshake {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
    },
}

pub fn run(app: &App, command: MtkCommand) -> Result<()> {
    match command {
        MtkCommand::Handshake { serial } => {
            let mut device = BromDevice::open_with_timeout(serial.as_deref(), app.timeout)?;
            let info = device.info().clone();
            let handshake = device.handshake()?;

            if app.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "usb": info,
                        "handshake": handshake,
                        "experimental": true,
                    }))?
                );
                return Ok(());
            }

            println!("MediaTek BROM detected (experimental)");
            println!(
                "USB:       {:04x}:{:04x} at {}",
                info.vendor_id, info.product_id, info.location
            );
            println!("Interface: {}", info.interface_number);
            println!("Handshake: 0x{:02x} received", handshake.response);
            println!("Scope:     handshake only; Download Agent upload is not implemented.");
            Ok(())
        }
    }
}
