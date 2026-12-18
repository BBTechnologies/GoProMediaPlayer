use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "GoProMediaPlayer",
    version,
    about = "GoPro media management and playback"
)]
pub struct Cli {
    /// GoPro camera serial number
    #[arg(short, long)]
    pub serial_number: String,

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
    Process {
    #[arg(short, long, default_value = "downloads")]
    output_dir: PathBuf,
},
}