use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::{Amount, JobId, Skills, VehicleId};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Input {
    pub jobs: Vec<Job>,
    #[serde(default)]
    pub shipments: Vec<Shipment>,
    pub vehicles: Vec<Vehicle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrices: Option<HashMap<String, MatrixSet>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Job {
    pub id: JobId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depot_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_index: Option<usize>,
    #[serde(default)]
    pub setup: u64,
    #[serde(default)]
    pub service: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_per_type: Option<HashMap<String, u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_per_type: Option<HashMap<String, u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pickup: Option<Amount>,
    #[serde(default)]
    pub skills: Skills,
    #[serde(default)]
    pub priority: u8,
    #[serde(default)]
    pub time_windows: Vec<TimeWindow>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Shipment {
    pub pickup: ShipmentStep,
    pub delivery: ShipmentStep,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depot_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(default)]
    pub skills: Skills,
    #[serde(default)]
    pub priority: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ShipmentStep {
    pub id: JobId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_index: Option<usize>,
    #[serde(default)]
    pub setup: u64,
    #[serde(default)]
    pub service: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_per_type: Option<HashMap<String, u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_per_type: Option<HashMap<String, u64>>,
    #[serde(default)]
    pub time_windows: Vec<TimeWindow>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Vehicle {
    pub id: VehicleId,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depot_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<Amount>,
    #[serde(default)]
    pub costs: VehicleCosts,
    #[serde(default)]
    pub skills: Skills,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_window: Option<TimeWindow>,
    #[serde(default)]
    pub breaks: Vec<Break>,
    #[serde(default = "default_speed_factor")]
    pub speed_factor: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tasks: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_travel_time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_distance: Option<u64>,
    #[serde(default)]
    pub steps: Vec<VehicleStep>,
}

fn default_profile() -> String {
    "car".to_string()
}

fn default_speed_factor() -> f64 {
    1.0
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VehicleCosts {
    #[serde(default)]
    pub fixed: u64,
    #[serde(default = "default_per_hour")]
    pub per_hour: u64,
    #[serde(default)]
    pub per_km: u64,
}

fn default_per_hour() -> u64 {
    3600
}

impl Default for VehicleCosts {
    fn default() -> Self {
        Self {
            fixed: 0,
            per_hour: default_per_hour(),
            per_km: 0,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Break {
    pub id: JobId,
    #[serde(default)]
    pub time_windows: Vec<TimeWindow>,
    #[serde(default)]
    pub service: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_load: Option<Amount>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VehicleStep {
    pub r#type: StepType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<JobId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_after: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_before: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StepType {
    Start,
    Job,
    Pickup,
    Delivery,
    Break,
    End,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct TimeWindow(pub u64, pub u64);

impl TimeWindow {
    pub fn new(start: u64, end: u64) -> Self {
        Self(start, end)
    }

    pub fn start(&self) -> u64 {
        self.0
    }

    pub fn end(&self) -> u64 {
        self.1
    }

    pub fn contains(&self, time: u64) -> bool {
        time >= self.start() && time <= self.end()
    }

    pub fn overlaps(&self, other: &TimeWindow) -> bool {
        self.start() <= other.end() && other.start() <= self.end()
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Coordinates(pub f64, pub f64);

impl Coordinates {
    pub fn new(lon: f64, lat: f64) -> Self {
        Self(lon, lat)
    }

    pub fn lon(&self) -> f64 {
        self.0
    }

    pub fn lat(&self) -> f64 {
        self.1
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MatrixSet {
    pub durations: Vec<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distances: Option<Vec<Vec<u64>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub costs: Option<Vec<Vec<u64>>>,
}

impl Input {
    pub fn validate(&self) -> crate::Result<()> {
        let mut job_ids = std::collections::HashSet::new();
        for job in &self.jobs {
            if !job_ids.insert(job.id) {
                return Err(crate::Error::InvalidInput(format!(
                    "Duplicate job ID: {}",
                    job.id
                )));
            }
        }

        for shipment in &self.shipments {
            if !job_ids.insert(shipment.pickup.id) {
                return Err(crate::Error::InvalidInput(format!(
                    "Duplicate pickup ID: {}",
                    shipment.pickup.id
                )));
            }
            if !job_ids.insert(shipment.delivery.id) {
                return Err(crate::Error::InvalidInput(format!(
                    "Duplicate delivery ID: {}",
                    shipment.delivery.id
                )));
            }
        }

        let mut vehicle_ids = std::collections::HashSet::new();
        for vehicle in &self.vehicles {
            if !vehicle_ids.insert(vehicle.id) {
                return Err(crate::Error::InvalidInput(format!(
                    "Duplicate vehicle ID: {}",
                    vehicle.id
                )));
            }

            if vehicle.start.is_none()
                && vehicle.start_index.is_none()
                && vehicle.end.is_none()
                && vehicle.end_index.is_none()
            {
                return Err(crate::Error::InvalidInput(format!(
                    "Vehicle {} must have at least start or end location",
                    vehicle.id
                )));
            }

            if vehicle.speed_factor <= 0.0 || vehicle.speed_factor > 5.0 {
                return Err(crate::Error::InvalidInput(format!(
                    "Vehicle {} speed_factor must be in range (0, 5]",
                    vehicle.id
                )));
            }

            for job in &self.jobs {
                if job.priority > 100 {
                    return Err(crate::Error::InvalidInput(format!(
                        "Job {} priority must be in range [0, 100]",
                        job.id
                    )));
                }
            }
        }

        Ok(())
    }
}
