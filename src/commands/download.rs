
use anyhow::{bail, Context, Result, anyhow};
use std::path::{Path};
use std::time::{Duration, Instant};
use tokio::fs::{self, OpenOptions};
use tokio::io::AsyncWriteExt;
use tracing::info;

use crate::gopro::{GoProApi, MediaDirectory, MediaFile, MediaList};
use crate::utils::reveal_in_file_manager;

pub async fn execute(
    gopro: &impl GoProApi,
    filename: &str,
    output_dir: &Path,
) -> Result<()> {

    // Retrieve current camera media list
    let media_list = gopro.get_media_list().await?;

    let (directory, file) = find_media_file(&media_list, filename)?;

    info!("\nPreparing download");
    info!("File: {}", file.filename);
    info!("Directory: {}", directory.directory);

    let expected_size: u64 = file.size.parse()
        .context("Invalid file size returned by GoPro")?;

    info!(
        "Expected size: {:.2} GB",
        expected_size as f64 / 1_000_000_000.0
    );

    // Prepare local destination
    fs::create_dir_all(output_dir)
        .await
        .context("Failed to create output directory")?;

    let output_path = output_dir.join(&file.filename);

    let partial_path = output_dir.join(
        format!("{}.part", file.filename)
    );

    if fs::try_exists(&output_path).await? {
        bail!(
            "File already exists: {}",
            output_path.display()
        );
    }

    download_to_temp(
        gopro,
        &directory.directory,
        &file.filename,
        expected_size,
        &partial_path
    ).await?;

    finalise_download(&partial_path, &output_path).await?;

    Ok(())
}

fn find_media_file<'a>(
    media_list: &'a MediaList,
    filename: &str
) -> Result<(&'a MediaDirectory, &'a MediaFile)> {

    // Locate requested file and its directory
    let mut found = None;

    for directory in media_list.media.iter() {
        for file in directory.files.iter() {
            if file.filename.eq_ignore_ascii_case(filename) {
                if found.is_some() {
                    bail!("Duplicate media file: {}", filename);
                }

                found = Some((directory, file));
            }
        }
    }

    found.ok_or_else(|| anyhow!("No media files found for: {}", filename))
}

async fn download_to_temp(
    gopro: &impl GoProApi,
    directory: &str,
    filename: &str,
    expected_size: u64,
    partial_path: &Path
) -> Result<()> {
    info!("Downloading: {}", filename);

    // Create temporary file
    let mut output_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial_path)
        .await
        .context("Could not create temporary download file")?;

    // Stream video from GoPro
    let download_result: Result<()> = async {

        let mut response = gopro
            .get_video(directory, filename)
            .await?;

        let mut downloaded: u64 = 0;
        let mut last_report = Instant::now();

        while let Some(chunk) = response.chunk().await? {

            output_file.write_all(&chunk).await?;

            downloaded += chunk.len() as u64;

            // Report progress approximately once per second
            if last_report.elapsed() >= Duration::from_secs(1) {

                if expected_size > 0 {

                    info!(
                        "Downloaded: {:.2} / {:.2} GB ({:.1}%)",
                        downloaded as f64 / 1_000_000_000.0,
                        expected_size as f64 / 1_000_000_000.0,
                        downloaded as f64 / expected_size as f64 * 100.0
                    );
                }

                last_report = Instant::now();
            }
        }

        output_file.flush().await?;

        // Validate against camera media list
        if downloaded != expected_size {

            bail!(
                "Download size mismatch. Expected {} bytes, received {} bytes",
                expected_size,
                downloaded
            );
        }

        Ok(())

    }.await;

    // Close the temporary file before renaming
    drop(output_file);

    // Handle download errors and remove incomplete file
    if let Err(error) = download_result {

        let _ = fs::remove_file(&partial_path).await;

        return Err(error);
    }

    Ok(())
}

async fn finalise_download(
    partial_path: &Path,
    output_path: &Path,
) -> Result<()> {

    // Finalise download
    fs::rename(&partial_path, &output_path)
        .await
        .context("Failed to finalise downloaded video")?;

    info!("\nDownload completed successfully!");
    info!("Saved to: {}", output_path.display());

    // Open Finder and highlight the downloaded file
    reveal_in_file_manager::reveal_in_finder(&output_path)?;
    Ok(())
}