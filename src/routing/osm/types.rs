use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsmNode {
    pub id: i64,
    pub lat: f64,
    pub lon: f64,
}

impl OsmNode {
    pub fn new(id: i64, lat: f64, lon: f64) -> Self {
        Self { id, lat, lon }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsmWay {
    pub id: i64,
    pub nodes: Vec<i64>,
    pub tags: HashMap<String, String>,
}

impl OsmWay {
    pub fn new(id: i64, nodes: Vec<i64>, tags: HashMap<String, String>) -> Self {
        Self { id, nodes, tags }
    }
}

impl OsmWay {
    pub fn get_tag(&self, key: &str) -> Option<&String> {
        self.tags.get(key)
    }
    
    pub fn is_oneway(&self) -> bool {
        self.tags.get("oneway").map(|v| v == "yes").unwrap_or(false)
    }
    
    pub fn highway_type(&self) -> Option<&String> {
        self.tags.get("highway")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpeedProfile {
    pub motorway: f64,
    pub trunk: f64,
    pub primary: f64,
    pub secondary: f64,
    pub tertiary: f64,
    pub residential: f64,
    pub service: f64,
    pub unclassified: f64,
}

impl SpeedProfile {
    pub fn iran_car() -> Self {
        Self {
            motorway: 110.0,
            trunk: 90.0,
            primary: 70.0,
            secondary: 60.0,
            tertiary: 50.0,
            residential: 40.0,
            service: 20.0,
            unclassified: 50.0,
        }
    }
    
    pub fn iran_truck() -> Self {
        Self {
            motorway: 90.0,
            trunk: 75.0,
            primary: 60.0,
            secondary: 50.0,
            tertiary: 40.0,
            residential: 30.0,
            service: 15.0,
            unclassified: 40.0,
        }
    }
    
    pub fn get_speed(&self, highway_type: &str) -> f64 {
        match highway_type {
            "motorway" | "motorway_link" => self.motorway,
            "trunk" | "trunk_link" => self.trunk,
            "primary" | "primary_link" => self.primary,
            "secondary" | "secondary_link" => self.secondary,
            "tertiary" | "tertiary_link" => self.tertiary,
            "residential" | "living_street" => self.residential,
            "service" => self.service,
            _ => self.unclassified,
        }
    }
}
