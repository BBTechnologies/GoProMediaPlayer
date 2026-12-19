
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

pub fn reveal_in_finder(path: &Path) -> Result<()> {

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .context("Failed to open Finder")?;
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;

        bail!("Finder integration is only supported on macOS");
    }

    Ok(())
}
