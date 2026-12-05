mod cli;
mod commands;
mod gopro;
mod utils;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {

    let cli = cli::Cli::parse();

    let gopro = gopro::GoProClient::new(cli.base_url)?;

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
    }

    Ok(())
}