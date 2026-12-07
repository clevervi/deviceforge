use anyhow::Result;
use serde::Serialize;

use crate::app::App;

#[derive(Serialize)]
struct ProtocolRow<'a> {
    id: &'a str,
    name: &'a str,
    support: String,
    validation: String,
    capabilities: Vec<&'static str>,
    description: &'a str,
    limitations: &'a [&'a str],
}

pub fn run(app: &App) -> Result<()> {
    let rows: Vec<ProtocolRow<'_>> = app
        .registry
        .metadata()
        .map(|metadata| ProtocolRow {
            id: metadata.id.as_str(),
            name: metadata.name,
            support: metadata.support.to_string(),
            validation: metadata.validation.to_string(),
            capabilities: metadata
                .capabilities
                .iter()
                .map(|capability| capability.label())
                .collect(),
            description: metadata.description,
            limitations: metadata.limitations,
        })
        .collect();

    if app.json {
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }

    println!(
        "{:<18}  {:<22}  {:<15}  {:<17}  CAPABILITIES",
        "ID", "NAME", "SUPPORT", "VALIDATION"
    );
    println!("{}", "-".repeat(112));
    for row in &rows {
        println!(
            "{:<18}  {:<22}  {:<15}  {:<17}  {}",
            row.id,
            row.name,
            row.support,
            row.validation,
            row.capabilities.join(", ")
        );
        println!("  {}", row.description);
        for limitation in row.limitations {
            println!("  - {limitation}");
        }
    }

    println!(
        "\nLegend: IMPLEMENTED = tested without hardware; SIMULATED = validated against simulated transports/servers; HARDWARE_PENDING = not validated on physical devices."
    );
    Ok(())
}
