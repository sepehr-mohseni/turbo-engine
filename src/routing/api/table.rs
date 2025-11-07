use crate::routing::types::Location;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRequest {
    pub sources: Vec<Location>,
    #[serde(default)]
    pub destinations: Option<Vec<Location>>,
    #[serde(default = "default_profile")]
    pub profile: String,
}

fn default_profile() -> String {
    "car".to_string()
}

impl TableRequest {
    pub fn new(sources: Vec<Location>) -> Self {
        Self {
            sources,
            destinations: None,
            profile: "car".to_string(),
        }
    }
    
    pub fn with_destinations(mut self, destinations: Vec<Location>) -> Self {
        self.destinations = Some(destinations);
        self
    }
    
    pub fn with_profile(mut self, profile: impl Into<String>) -> Self {
        self.profile = profile.into();
        self
    }
    
    pub fn get_destinations(&self) -> &[Location] {
        self.destinations.as_ref().map(|d| d.as_slice()).unwrap_or(&self.sources)
    }
}
