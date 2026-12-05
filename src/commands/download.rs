
use anyhow::{bail, Context, Result};
use std::path::{Path};
use std::time::{Duration, Instant};
use tokio::fs::{self, OpenOptions};
use tokio::io::AsyncWriteExt;

use crate::gopro::{GoProApi, MediaDirectory, MediaFile};
use crate::utils::finder;

pub async fn execute(
    gopro: &impl GoProApi,
    filename: &str,
    output_dir: &Path,
) -> Result<()> {

    // Retrieve current camera media list
    let media_list = gopro.get_media_list().await?;

    // Locate requested file and its directory
    let matches: Vec<(&MediaDirectory, &MediaFile)> =
        media_list.media
            .iter()
            .flat_map(|directory| {
                directory.files.iter().filter_map(move |file| {
                    if file.filename.eq_ignore_ascii_case(filename) {
                        Some((directory, file))
                    } else {
                        None
                    }
                })
            })
            .collect();

    let (directory, file) = match matches.as_slice() {
        [] => bail!("File not found on GoPro: {}", filename),

        [single] => *single,

        _ => bail!(
            "Multiple files named {} found on GoPro. Filename must be unique.",
            filename
        ),
    };

    let camera_directory = &directory.directory;
    let camera_filename = &file.filename;

    println!("\nPreparing download");
    println!("File: {}", camera_filename);
    println!("Directory: {}", camera_directory);

    let expected_size: u64 = file.size.parse()
        .context("Invalid file size returned by GoPro")?;

    println!(
        "Expected size: {:.2} GB",
        expected_size as f64 / 1_000_000_000.0
    );

    // Prepare local destination
    fs::create_dir_all(output_dir)
        .await
        .context("Failed to create output directory")?;

    let output_path = output_dir.join(camera_filename);

    let partial_path = output_dir.join(
        format!("{}.part", camera_filename)
    );

    if fs::try_exists(&output_path).await? {
        bail!(
            "File already exists: {}",
            output_path.display()
        );
    }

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
            .get_video(camera_directory, camera_filename)
            .await?;

        let content_length = response.content_length();

        let mut downloaded: u64 = 0;
        let mut last_report = Instant::now();

        while let Some(chunk) = response.chunk().await? {

            output_file.write_all(&chunk).await?;

            downloaded += chunk.len() as u64;

            // Report progress approximately once per second
            if last_report.elapsed() >= Duration::from_secs(1) {

                if let Some(total) = content_length {

                    let percentage =
                        downloaded as f64 / total as f64 * 100.0;

                    println!(
                        "Downloaded: {:.2} / {:.2} GB ({:.1}%)",
                        downloaded as f64 / 1_000_000_000.0,
                        total as f64 / 1_000_000_000.0,
                        percentage
                    );

                } else {

                    println!(
                        "Downloaded: {:.2} GB",
                        downloaded as f64 / 1_000_000_000.0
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

    // Finalise download
    fs::rename(&partial_path, &output_path)
        .await
        .context("Failed to finalise downloaded video")?;

    println!("\nDownload completed successfully!");
    println!("Saved to: {}", output_path.display());

    // Open Finder and highlight the downloaded file
    finder::reveal_in_finder(&output_path)?;

    Ok(())
}
