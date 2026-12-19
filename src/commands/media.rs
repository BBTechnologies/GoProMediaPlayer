use anyhow::{bail, Result};
use crate::gopro::{GoProApi, MediaDirectory, MediaFile};
use crate::gopro::MediaList;
use tracing::info;

pub async fn execute(gopro: &impl GoProApi) -> Result<MediaList> {
    let media_list = gopro.get_media_list().await?;

    display_media(&media_list);

    Ok(media_list)
}

fn display_media(media_list: &MediaList) {

    info!("\nGoPro Media Library");
    info!("========================================");
    info!("Media ID: {}", media_list.identifier);

    let summary = calculate_summary(media_list);

    for directory in media_list.media.iter() {
        for file in directory.files.iter() {
            info!("{}", file.filename);
        }
    }

    info!("Total files: {}", summary.total_files);
    info!("MP4 videos:  {}", summary.total_videos);
}

#[allow(dead_code)]
pub struct MediaSummary {
    pub total_files: usize,
    pub total_videos: usize,
}

pub fn calculate_summary(media_list: &MediaList) -> MediaSummary {
    let total_files = media_list.media
        .iter()
        .map(|media_directory| media_directory.files.len())
        .sum();

    let total_videos = media_list.media
        .iter()
        .flat_map(|media_directory| &media_directory.files)
        .filter(|file| {
            file.filename.to_lowercase().ends_with(".mp4")
        })
        .count();

    MediaSummary {
        total_files,
        total_videos
    }
}

#[test]
fn test_media_summary() {
    let media_list = MediaList {
        identifier: "test-GoPro".to_string(),
        media: vec![
            MediaDirectory {
                directory: "100GOPRO".to_string(),
                files: vec![
                    create_test_file("file1.mp4"),
                    create_test_file("file2.mp4"),
                    create_test_file("file2.ttt"),
                ]
            }
        ]
    };

    let summary = calculate_summary(&media_list);
    assert_eq!(summary.total_videos, 2);
    assert_eq!(summary.total_files, 3);
}

fn create_test_file(filename: &str) -> MediaFile {
    MediaFile {
        filename: filename.to_string(),
        size: "1000000".to_string(),
        created: "2026-12-11T10:00:00".to_string(),
        modified: "NO".to_string(),
        low_res_size: None,
        low_res_status: None,
    }
}