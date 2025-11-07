use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub distance: f64,
    pub duration: f64,
    pub geometry: Option<Vec<(f64, f64)>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Matrix {
    pub durations: Vec<Vec<f64>>,
    pub distances: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReverseGeocodeResult {
    pub location: Location,
    pub snapped_location: Location,
    pub distance_meters: f64,
    pub road_name: Option<String>,
    pub road_type: Option<String>,
}

impl Matrix {
    pub fn new(size: usize) -> Self {
        Self {
            durations: vec![vec![f64::INFINITY; size]; size],
            distances: vec![vec![f64::INFINITY; size]; size],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearestPoint {
    pub location: Location,
    pub distance: f64,
    pub name: Option<String>,
}
