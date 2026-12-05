use anyhow::Result;
use crate::gopro::GoProApi;
use crate::gopro::MediaList;

pub async fn execute(gopro: &impl GoProApi) -> Result<MediaList> {
    let media_list = gopro.get_media_list().await?;

    display_media(&media_list);

    Ok(media_list)
}

fn display_media(media_list: &MediaList) {

    println!("\nGoPro Media Library");
    println!("========================================");

    println!("Media ID: {}", media_list.identifier);

    let mut total_files = 0;
    let mut total_videos = 0;

    for directory in &media_list.media {

        println!("\nDirectory: {}", directory.directory);

        for file in &directory.files {

            total_files += 1;

            if file.filename.to_lowercase().ends_with(".mp4") {

                total_videos += 1;

                let size_bytes =
                    file.size.parse::<u64>().unwrap_or(0);

                let size_gb =
                    size_bytes as f64 / 1_000_000_000.0;

                println!("\nVideo: {}", file.filename);
                println!("  Size: {:.2} GB", size_gb);
                println!("  Created: {}", file.created);
                println!("  Modified: {}", file.modified);

                if let Some(size) = &file.low_res_size {
                    println!("  LRV size: {} bytes", size);
                }

                if let Some(status) = &file.low_res_status {
                    println!("  LRV status: {}", status);
                }
            }
        }
    }

    println!("\n========================================");
    println!("Total files: {}", total_files);
    println!("MP4 videos:  {}", total_videos);
}
