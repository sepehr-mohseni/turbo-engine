use crate::routing::types::Location;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearestRequest {
    pub location: Location,
    #[serde(default = "default_number")]
    pub number: usize,
    #[serde(default = "default_profile")]
    pub profile: String,
}

fn default_number() -> usize {
    1
}

fn default_profile() -> String {
    "car".to_string()
}

impl NearestRequest {
    pub fn new(location: Location) -> Self {
        Self {
            location,
            number: 1,
            profile: "car".to_string(),
        }
    }
    
    pub fn with_number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
    
    pub fn with_profile(mut self, profile: impl Into<String>) -> Self {
        self.profile = profile.into();
        self
    }
}
