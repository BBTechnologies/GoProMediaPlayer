use anyhow::Result;
use ::csv::Writer;
use crate::gps::models::gps_point::GpsPoint;
use crate::gps::output::{GpsOutput};

pub struct CsvOutput {
    writer: Writer<std::fs::File>,
}

impl CsvOutput {

    pub fn new(filename: &str) -> Result<Self> {
        let mut writer = Writer::from_path(filename)?;
        // Write CSV header
        writer.write_record([
            "timestamp",
            "latitude",
            "longitude",
            "altitude",
            "speed_2d",
            "speed_3d",
        ])?;

        Ok(Self { writer })
    }
}

impl GpsOutput for CsvOutput {
    fn write_point(&mut self, point: &GpsPoint) -> anyhow::Result<()> {
        self.writer.serialize((
            &point.timestamp,
            point.latitude,
            point.longitude,
            point.altitude,
            point.speed_2d,
            point.speed_3d,
        ))?;

        Ok(())
    }

    fn finish(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}