use anyhow::{bail, Result};
use chrono::DateTime;
use telemetry_parser::tags_impl::{
    Scalar,
    TagMap,
    TagValue,
};

use crate::gps::models::gps_point::GpsPoint;

const UNIX_TO_2000: f64 = 946_684_800.0;
const SECONDS_PER_DAY: f64 = 86_400.0;

/// Extract GPS points from a GPS9 telemetry group.
pub fn points_from_gps9(map: &TagMap) -> Result<Vec<GpsPoint>> {
    let scales = gps9_scales(map)?;
    let mut points = Vec::new();

    for tag in map.values() {
        if tag.description != "GPS9" {
            continue;
        }

        let TagValue::Vec_Vec_Scalar(rows) = &tag.value else {
            bail!("Unexpected data type for GPS9 tag");
        };

        for row in rows.get() {
            if let Some(point) = point_from_gps9_row(row, &scales)? {
                points.push(point);
            }
        }
    }

    Ok(points)
}

/// Decode one GPS9 telemetry row.
fn point_from_gps9_row(
    row: &[Scalar],
    scales: &[f64],
) -> Result<Option<GpsPoint>> {
    if row.len() < 9 {
        bail!("GPS9 row contains fewer than 9 values");
    }

    if scales.len() != 9 {
        bail!("GPS9 requires exactly 9 scale factors");
    }

    let mut values = Vec::with_capacity(9);

    for (value, scale) in row.iter().zip(scales) {
        if !scale.is_finite() || *scale == 0.0 {
            bail!("Invalid GPS9 scale factor: {scale}");
        }

        values.push(scalar_f64(value)? / scale);
    }

    // GPS fix: 2D or better.
    if values[8] < 2.0 {
        return Ok(None);
    }

    // GPS9 timestamp: days since 2000-01-01 plus seconds since midnight.
    let timestamp_seconds =
        UNIX_TO_2000 + values[5] * SECONDS_PER_DAY + values[6];

    let timestamp = DateTime::from_timestamp(
        timestamp_seconds as i64,
        ((timestamp_seconds.fract() * 1_000_000_000.0).round()) as u32,
    )
        .ok_or_else(|| anyhow::anyhow!("Invalid GPS9 timestamp"))?
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);

    Ok(Some(GpsPoint {
        timestamp,
        latitude: values[0],
        longitude: values[1],
        altitude: Option::from(values[2]),
        speed_2d: Option::from(values[3]),
        speed_3d: Option::from(values[4]),
    }))
}

/// GPS9 scale factors, read from the SCAL tag when available.
fn gps9_scales(map: &TagMap) -> Result<Vec<f64>> {
    for tag in map.values() {
        if tag.description == "SCAL" {
            if let TagValue::Vec_i32(values) = &tag.value {
                let scales: Vec<f64> = values
                    .get()
                    .iter()
                    .map(|v| *v as f64)
                    .collect();

                if scales.len() == 9 {
                    return Ok(scales);
                }
            }
        }
    }

    // Default GPS9 scale factors.
    Ok(vec![
        1e7, 1e7, 1e3, 1e3, 1e2, 1.0, 1e3, 1e2, 1.0,
    ])
}

/// Convert a telemetry scalar into f64.
fn scalar_f64(value: &Scalar) -> Result<f64> {
    let value = match value {
        Scalar::i8(v) => *v as f64,
        Scalar::u8(v) => *v as f64,
        Scalar::i16(v) => *v as f64,
        Scalar::u16(v) => *v as f64,
        Scalar::i32(v) => *v as f64,
        Scalar::u32(v) => *v as f64,
        Scalar::i64(v) => *v as f64,
        Scalar::u64(v) => *v as f64,
        Scalar::f32(v) => *v as f64,
        Scalar::f64(v) => *v,
        _ => bail!("Unsupported scalar type in GPS9 row"),
    };

    if !value.is_finite() {
        bail!("Non-finite value in GPS9 row");
    }

    Ok(value)
}
