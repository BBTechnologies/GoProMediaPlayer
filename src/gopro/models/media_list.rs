use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct MediaList {

    #[serde(rename = "id")]
    pub identifier: String,

    pub media: Vec<MediaDirectory>,
}

#[derive(Debug, Deserialize)]
pub struct MediaDirectory {

    #[serde(rename = "d")]
    pub directory: String,

    #[serde(rename = "fs")]
    pub files: Vec<MediaFile>,
}

#[derive(Debug, Deserialize)]
pub struct MediaFile {

    #[serde(rename = "n")]
    pub filename: String,

    #[serde(rename = "s")]
    pub size: String,

    #[serde(rename = "cre")]
    pub created: String,

    #[serde(rename = "mod")]
    pub modified: String,

    #[serde(rename = "glrv")]
    pub low_res_size: Option<String>,

    #[serde(rename = "ls")]
    pub low_res_status: Option<String>,
}
