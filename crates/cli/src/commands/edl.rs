use anyhow::Result;
use clap::Subcommand;
use deviceforge_qualcomm::{SaharaDevice, SaharaRequest};

use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum EdlCommand {
    /// Perform the Sahara hello exchange and report the first request
    Hello {
        #[arg(long, value_name = "SERIAL")]
        serial: Option<String>,
    },
}

pub fn run(app: &App, command: EdlCommand) -> Result<()> {
    match command {
        EdlCommand::Hello { serial } => {
            let mut device = SaharaDevice::open_with_timeout(serial.as_deref(), app.timeout)?;
            let info = device.info().clone();
            let negotiation = device.negotiate()?;

            if app.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "usb": info,
                        "negotiation": negotiation,
                        "experimental": true,
                    }))?
                );
                return Ok(());
            }

            println!("Qualcomm EDL detected (experimental)");
            println!(
                "USB:          {:04x}:{:04x} at {}",
                info.vendor_id, info.product_id, info.location
            );
            println!(
                "Sahara:       version {} (minimum {})",
                negotiation.hello.version, negotiation.hello.version_min
            );
            println!("Mode:         {:?}", negotiation.hello.mode);
            println!("max_cmd_len:  {}", negotiation.hello.max_cmd_len);
            match negotiation.request {
                Some(SaharaRequest::ReadData {
                    image_id,
                    offset,
                    length,
                }) => {
                    println!(
                        "Request:      READ_DATA image_id={image_id} offset=0x{offset:x} length={length} ({})",
                        deviceforge_core::format_bytes(u64::from(length))
                    );
                    println!(
                        "Scope:        negotiation only; Firehose programming is not implemented."
                    );
                }
                Some(SaharaRequest::Execute { command }) => {
                    println!("Request:      EXECUTE command=0x{command:x}");
                }
                Some(SaharaRequest::Done) => println!("Request:      DONE"),
                Some(SaharaRequest::CommandReady) => println!("Request:      CMD_READY"),
                Some(SaharaRequest::ImageTransferEnd) => {
                    println!("Request:      END_IMAGE_TX")
                }
                Some(SaharaRequest::Other { command, length }) => {
                    println!("Request:      command 0x{command:x} ({length} bytes)");
                }
                None => println!("Request:      none (timeout)"),
            }
            Ok(())
        }
    }
}
