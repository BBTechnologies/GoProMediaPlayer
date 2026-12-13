#[derive(Debug)]
pub struct GpsPoint {
    pub timestamp: String,
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
    pub speed_2d: Option<f64>,
    pub speed_3d: Option<f64>,
}