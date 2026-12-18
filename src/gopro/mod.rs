pub mod client;
pub mod models;

pub use client::{GoProApi, GoProClient};
use anyhow::{bail, Result};

pub use models::{
    CameraState,
    MediaList,
    MediaDirectory,
    MediaFile,
};

pub fn get_base_url(serial_number: &str) -> Result<String> {
    if serial_number.len() < 3 {
        bail!("Invalid camera serial number");
    }

    let suffix = &serial_number[serial_number.len() - 3..];

    if !suffix.chars().all(|c| c.is_ascii_digit()) {
        bail!("Invalid camera serial number");
    }

    let digits: Vec<u32> = suffix
        .chars()
        .map(|c| c.to_digit(10).unwrap())
        .collect();

    let x = digits[0];
    let yz = format!("{}{}", digits[1], digits[2]);

    Ok(format!("http://172.2{x}.1{yz}.51:8080"))
}