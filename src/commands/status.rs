
use anyhow::Result;
use serde_json;
use tracing::info;

use crate::gopro::{CameraState, GoProApi};

pub async fn execute(gopro: &impl  GoProApi) -> Result<CameraState> {

    info!("Retrieving camera state...");

    let state = gopro.get_camera_state().await?;

    info!("{}", serde_json::to_string_pretty(&state)?);

    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use crate::gopro::models::camera_state::StatusValue;

    struct MockGoProClient {
        state: CameraState,
    }

    impl GoProApi for MockGoProClient {
        async fn get_camera_state(&self) -> Result<CameraState> {
            Ok(self.state.clone())
        }

        async fn get_media_list(&self) -> Result<crate::gopro::MediaList> {
            unimplemented!()
        }

        async fn get_video(
            &self,
            _directory: &str,
            _filename: &str,
        ) -> Result<reqwest::Response> {
            unimplemented!()
        }
    }

    #[tokio::test]
    async fn test_correct_camera_state() {
        let expected_state = CameraState {
            status: HashMap::from([
                ("1".to_string(), StatusValue::Integer(1)),
                ("2".to_string(), StatusValue::Integer(0)),
            ]),
            settings: HashMap::from([
                ("1".to_string(), 4),
                ("2".to_string(), 60),
            ]),
        };

        let mock = MockGoProClient {
            state: expected_state.clone(),
        };

        let actual_state = execute(&mock).await.unwrap();

        assert_eq!(actual_state, expected_state);
    }
}