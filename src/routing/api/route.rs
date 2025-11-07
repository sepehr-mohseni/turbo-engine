use crate::routing::types::Location;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteRequest {
    pub locations: Vec<Location>,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub alternatives: bool,
    #[serde(default)]
    pub steps: bool,
    #[serde(default)]
    pub geometries: String,
}

fn default_profile() -> String {
    "car".to_string()
}

impl RouteRequest {
    pub fn new(locations: Vec<Location>) -> Self {
        Self {
            locations,
            profile: "car".to_string(),
            alternatives: false,
            steps: true,
            geometries: "polyline".to_string(),
        }
    }
    
    pub fn with_profile(mut self, profile: impl Into<String>) -> Self {
        self.profile = profile.into();
        self
    }
    
    pub fn with_alternatives(mut self, alternatives: bool) -> Self {
        self.alternatives = alternatives;
        self
    }
}
