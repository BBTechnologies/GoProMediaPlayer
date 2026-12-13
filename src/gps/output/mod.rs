use crate::gps::models::gps_point::GpsPoint;
use anyhow::Result;
pub mod csv;
pub mod gpx;
pub mod geojson;

pub trait GpsOutput {
    fn write_point(&mut self, point: &GpsPoint) -> Result<()>;
    fn finish(&mut self) -> Result<()>;
}