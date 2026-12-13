use std::{
    fs::File,
    io::Write,
};

use anyhow::Result;
use geojson::{
    Feature,
    FeatureCollection,
    Geometry,
    JsonObject,
    JsonValue,
};

use crate::gps::{
    models::gps_point::GpsPoint,
    output::GpsOutput,
};
use tracing::info;

pub struct GeoJsonOutput {
    file: File,
    features: Vec<Feature>,
}

impl GeoJsonOutput {
    pub fn new(filename: &str) -> Result<Self> {
        let file = File::create(filename)?;

        Ok(Self {
            file,
            features: Vec::new(),
        })
    }
}

impl GpsOutput for GeoJsonOutput {
    fn write_point(&mut self, point: &GpsPoint) -> Result<()> {
        let mut properties = JsonObject::new();

        properties.insert(
            "timestamp".to_string(),
            JsonValue::from(point.timestamp.clone()),
        );

        properties.insert(
            "altitude".to_string(),
            JsonValue::from(point.altitude),
        );

        properties.insert(
            "speed_2d".to_string(),
            JsonValue::from(point.speed_2d),
        );

        properties.insert(
            "speed_3d".to_string(),
            JsonValue::from(point.speed_3d),
        );

        let feature = Feature {
            bbox: None,
            geometry: Some(Geometry::new_point([
                point.longitude,
                point.latitude,
            ])),
            id: None,
            properties: Some(properties),
            foreign_members: None,
        };

        self.features.push(feature);

        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        let collection = FeatureCollection {
            bbox: None,
            features: std::mem::take(&mut self.features),
            foreign_members: None,
        };

        serde_json::to_writer_pretty(&mut self.file, &collection)?;
        self.file.flush()?;

        Ok(())
    }
}