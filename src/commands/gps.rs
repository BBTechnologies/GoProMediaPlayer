use std::{
    fs::File,
    sync::{
        Arc,
        atomic::AtomicBool,
    },
    path::Path
};

use anyhow::{Context, bail, Result};
use telemetry_parser::Input;
use tracing::info;

use crate::gps::{
    models::gps_point::GpsPoint,
    telemetry::gps9::points_from_gps9,
    output::{
        GpsOutput,
        csv::CsvOutput,
        gpx::GpxOutput,
        geojson::GeoJsonOutput,
    },
};

const CSV_FILENAME: &str = "track.csv";
const GPX_FILENAME: &str = "track.gpx";
const GEO_JSON_FILENAME: &str = "track.geojson";

pub fn execute(filename: &str) -> Result<()> {
    info!("Executing GPS command for {}", filename);

    // Open MP4 file.
    let mut stream = File::open(filename)
        .with_context(|| format!("Failed to open {}", filename))?;

    let filesize = stream.metadata()
        .context("Failed to get file metadata")?
        .len();

    // Parse MP4 telemetry.
    let input = Input::from_stream(
        &mut stream,
        filesize,
        filename,
        |_| {},
        Arc::new(AtomicBool::new(false)),
    )?;

    // Extract GPS9 points from parsed samples.
    let samples = input.samples.as_ref()
        .context("No telemetry samples found")?;

    let mut gps_points: Vec<GpsPoint> = Vec::new();

    for sample in samples {
        let Some(grouped_tag_map) = &sample.tag_map else {
            continue;
        };

        for tag_map in grouped_tag_map.values() {
            let mut points = points_from_gps9(tag_map)?;
            gps_points.append(&mut points);
        }
    }

    if gps_points.is_empty() {
        bail!("No GPS9 points found in video");
    }

    info!("Extracted {} GPS points", gps_points.len());

    // Create output files.
    let output_dir = Path::new(filename)
        .parent()
        .with_context(|| format!("Failed to get parent directory of {}", filename))?;

    let csv_path = output_dir.join(CSV_FILENAME);
    let gpx_path = output_dir.join(GPX_FILENAME);
    let geo_json_path = output_dir.join(GEO_JSON_FILENAME);

    let mut outputs: Vec<Box<dyn GpsOutput>> = vec![
        Box::new(CsvOutput::new(csv_path.to_str().context("Invalid CSV path")?)?),
        Box::new(GpxOutput::new(gpx_path.to_str().context("Invalid GPX path")?)?),
        Box::new(GeoJsonOutput::new(geo_json_path.to_str().context("Invalid GeoJSON path")?)?),
    ];

    // Write GPS points.
    for point in &gps_points {
        for output in &mut outputs {
            output.write_point(point)?;
        }
    }

    // Finalise output files.
    for output in &mut outputs {
        output.finish()?;
    }

    info!("GPS output files created successfully");

    Ok(())
}