use serde::{Deserialize, Serialize};

use super::{input::{Coordinates, StepType}, Amount, JobId, VehicleId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Output {
    pub code: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub summary: Summary,
    pub unassigned: Vec<UnassignedTask>,
    pub routes: Vec<Route>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub cost: u64,
    pub routes: usize,
    pub unassigned: usize,
    pub setup: u64,
    pub service: u64,
    pub duration: u64,
    pub waiting_time: u64,
    pub priority: u64,
    pub violations: Vec<Violation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pickup: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub vehicle: VehicleId,
    pub steps: Vec<Step>,
    pub cost: u64,
    pub setup: u64,
    pub service: u64,
    pub duration: u64,
    pub waiting_time: u64,
    pub priority: u64,
    pub violations: Vec<Violation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pickup: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geometry: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub r#type: StepType,
    pub arrival: u64,
    pub duration: u64,
    pub setup: u64,
    pub service: u64,
    pub waiting_time: u64,
    pub violations: Vec<Violation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<JobId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<JobId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geometry: Option<Vec<Coordinates>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    pub cause: ViolationCause,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViolationCause {
    Delay,
    LeadTime,
    Load,
    MaxTasks,
    Skills,
    Precedence,
    MissingBreak,
    MaxTravelTime,
    MaxDistance,
    MaxLoad,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnassignedTask {
    pub id: JobId,
    pub r#type: TaskType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Coordinates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_index: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskType {
    Job,
    Pickup,
    Delivery,
}

impl Output {
    pub fn success(summary: Summary, routes: Vec<Route>, unassigned: Vec<UnassignedTask>) -> Self {
        Self {
            code: 0,
            error: None,
            summary,
            unassigned,
            routes,
        }
    }

    pub fn error(code: u8, message: String) -> Self {
        Self {
            code,
            error: Some(message),
            summary: Summary::empty(),
            unassigned: Vec::new(),
            routes: Vec::new(),
        }
    }
}

impl Summary {
    pub fn empty() -> Self {
        Self {
            cost: 0,
            routes: 0,
            unassigned: 0,
            setup: 0,
            service: 0,
            duration: 0,
            waiting_time: 0,
            priority: 0,
            violations: Vec::new(),
            amount: None,
            delivery: None,
            pickup: None,
            distance: None,
        }
    }
}
