use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CameraState {
    pub status: HashMap<String, i64>,
    pub settings: HashMap<String, i64>,
}