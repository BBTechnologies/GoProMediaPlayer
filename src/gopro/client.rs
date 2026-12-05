
use anyhow::{Context, Result};
use reqwest::{Client, Response};
use serde_json::Value;
use std::time::Duration;

use super::models::{CameraState, MediaList};

/// GoPro API interface.
///
/// Command handlers depend on this trait rather than GoProClient,
/// allowing mock implementations to be used in tests.
pub trait GoProApi {
    async fn get_camera_state(&self) -> Result<CameraState>;

    async fn get_media_list(&self) -> Result<MediaList>;

    async fn get_video(
        &self,
        directory: &str,
        filename: &str,
    ) -> Result<Response>;
}

/// Concrete GoPro API client.
pub struct GoProClient {
    client: Client,
    download_client: Client,
    base_url: String,
}

impl GoProClient {
    /// Creates a new GoPro client.
    pub fn new(base_url: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create GoPro API client")?;

        // Video downloads can take considerably longer than API requests.
        let download_client = Client::builder()
            .timeout(Duration::from_secs(6 * 60 * 60))
            .build()
            .context("Failed to create GoPro download client")?;

        Ok(Self {
            client,
            download_client,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    /// Performs a GET request and returns the JSON response.
    async fn get_json(&self, endpoint: &str) -> Result<Value> {
        let url = format!("{}{}", self.base_url, endpoint);

        let response = self.client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("GET request failed: {}", url))?
            .error_for_status()
            .with_context(|| format!("GoPro returned an error: {}", url))?;

        response
            .json::<Value>()
            .await
            .context("Failed to parse GoPro JSON response")
    }
}

/// Implements the GoPro API.
impl GoProApi for GoProClient {
    /// Retrieves the camera state.
    async fn get_camera_state(&self) -> Result<CameraState> {
        let response = self.get_json("/gopro/camera/state").await?;

        serde_json::from_value(response)
            .context("Failed to deserialize GoPro camera state")
    }

    /// Retrieves the camera media list.
    async fn get_media_list(&self) -> Result<MediaList> {
        let response = self.get_json("/gopro/media/list").await?;

        serde_json::from_value(response)
            .context("Failed to deserialize GoPro media list")
    }

    /// Retrieves a video response for streaming to disk.
    async fn get_video(
        &self,
        directory: &str,
        filename: &str,
    ) -> Result<Response> {
        let url = format!(
            "{}/videos/DCIM/{}/{}",
            self.base_url,
            directory,
            filename
        );

        self.download_client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Video download request failed: {}", filename))?
            .error_for_status()
            .with_context(|| format!("GoPro returned an error downloading: {}", filename))
    }
}
