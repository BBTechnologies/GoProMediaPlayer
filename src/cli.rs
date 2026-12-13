use clap::{Parser, Subcommand};
use std::path::PathBuf;

const DEFAULT_BASE_URL: &str = "http://172.27.161.51:8080";

#[derive(Parser, Debug)]
#[command(
    name = "GoProMediaPlayer",
    version,
    about = "GoPro media management and playback"
)]
pub struct Cli {
    /// GoPro camera API base URL
    #[arg(long, default_value = DEFAULT_BASE_URL)]
    pub base_url: String,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Retrieve camera state
    Status,

    /// List media files stored on the GoPro
    Media,

    /// Download a video from the GoPro
    Download {
        /// Camera filename, e.g. GX010353.MP4
        filename: String,

        /// Local destination directory
        #[arg(short, long, default_value = "downloads")]
        output_dir: PathBuf,
    },

    /// Extract GPS info and write to file
    Gps {
        /// The input path and filename
        filename: String,
    },
}