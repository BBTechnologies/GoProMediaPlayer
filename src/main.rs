mod cli;
mod commands;
mod gopro;
mod utils;
mod gps;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{
    EnvFilter,
};

#[tokio::main]
async fn main() -> Result<()> {

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = cli::Cli::parse();
    let base_url = gopro::get_base_url(&cli.serial_number)?;
    let gopro = gopro::GoProClient::new(base_url)?;

    match cli.command {
        cli::Command::Status => {
            commands::status::execute(&gopro).await?;
        }

        cli::Command::Media => {
            commands::media::execute(&gopro).await?;
        }

        cli::Command::Download {
            filename,
            output_dir,
        } => {
            commands::download::execute(
                &gopro,
                &filename,
                &output_dir,
            ).await?;
        }

        cli::Command::Gps {
            filename,
        } => {
            commands::gps::execute(
              &filename
            )?;
        }
        
        cli::Command::Process {
            output_dir,
        } => {
            commands::process::execute(
                &gopro,
                &output_dir,
            ).await?;
        }
    }

    Ok(())
}