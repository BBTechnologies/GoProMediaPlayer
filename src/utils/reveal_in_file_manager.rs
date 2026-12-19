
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

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg("/select,")
            .arg(path)
            .spawn()
            .context("Failed to open Windows Explorer")?;
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = path;
        anyhow::bail!("File manager integration is not supported on this OS");
    }

    Ok(())
}
