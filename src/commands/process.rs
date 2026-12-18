
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use tracing::info;

use crate::commands::{download, gps, media};
use crate::gopro::GoProApi;

pub async fn execute(
    gopro: &impl GoProApi,
    output_dir: &Path,
) -> Result<()> {
    info!("Starting GoPro media processing");

    // Retrieve the camera media list.
    let media_list = media::execute(gopro).await?;

    let mut processed = 0;

    // Process each MP4 file.
    for directory in &media_list.media {
        info!("Camera directory: {}", directory.directory);

        for file in &directory.files {
            if !file.filename.to_ascii_lowercase().ends_with(".mp4") {
                continue;
            }

            info!("Processing video: {}", file.filename);

            // Create a subdirectory using the video filename without extension.
            let stem = Path::new(&file.filename)
                .file_stem()
                .and_then(|s| s.to_str())
                .context("Invalid video filename")?;

            let video_dir: PathBuf = output_dir.join(stem);

            tokio::fs::create_dir_all(&video_dir)
                .await
                .with_context(|| {
                    format!(
                        "Failed to create directory: {}",
                        video_dir.display()
                    )
                })?;

            // Download the video into its subdirectory.
            download::execute(
                gopro,
                &file.filename,
                &video_dir,
            )
                .await
                .with_context(|| {
                    format!("Failed to download {}", file.filename)
                })?;

            // Build the full local path to the downloaded video.
            let video_path = video_dir.join(&file.filename);

            let video_path_str = video_path
                .to_str()
                .context("Invalid video path")?;

            // Extract GPS tracks from the downloaded video.
            gps::execute(video_path_str)
                .with_context(|| {
                    format!(
                        "GPS extraction failed for {}",
                        video_path.display()
                    )
                })?;

            processed += 1;

            info!("Completed processing: {}", file.filename);
        }
    }

    info!("GoPro media processing completed");
    info!("Videos processed: {}", processed);

    Ok(())
}
