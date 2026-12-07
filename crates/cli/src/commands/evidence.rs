use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use deviceforge_diagnostics::collect_evidence;

use crate::app::App;

pub fn run(app: &App, output: Option<PathBuf>) -> Result<()> {
    let report = collect_evidence(&app.database, &app.config_dir)?;
    let json = serde_json::to_string_pretty(&report)?;

    if let Some(path) = output {
        fs::write(&path, json)
            .with_context(|| format!("could not write evidence report to {}", path.display()))?;
        println!("Evidence report written to {}", path.display());
    } else {
        println!("{json}");
    }

    Ok(())
}
