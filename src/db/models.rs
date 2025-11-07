use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use super::schema::*;

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = route_telemetry)]
pub struct RouteTelemetry {
    pub id: i64,
    pub route_id: String,
    pub vehicle_id: i32,
    pub job_id: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub speed_kmh: Option<f32>,
    pub heading: Option<f32>,
    pub status: Option<String>,
    pub metadata: Option<JsonValue>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = route_telemetry)]
pub struct NewRouteTelemetry {
    pub route_id: String,
    pub vehicle_id: i32,
    pub job_id: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub speed_kmh: Option<f32>,
    pub heading: Option<f32>,
    pub status: Option<String>,
    pub metadata: Option<JsonValue>,
}

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = driver_feedback)]
pub struct DriverFeedback {
    pub id: i64,
    pub route_id: String,
    pub vehicle_id: i32,
    pub driver_id: Option<String>,
    pub rating: Option<i16>,
    pub issues: Option<JsonValue>,
    pub comments: Option<String>,
    pub completion_time_minutes: Option<i32>,
    pub fuel_consumed_liters: Option<f32>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = driver_feedback)]
pub struct NewDriverFeedback {
    pub route_id: String,
    pub vehicle_id: i32,
    pub driver_id: Option<String>,
    pub rating: Option<i16>,
    pub issues: Option<JsonValue>,
    pub comments: Option<String>,
    pub completion_time_minutes: Option<i32>,
    pub fuel_consumed_liters: Option<f32>,
}

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = vrp_instances)]
pub struct VrpInstance {
    pub id: i64,
    pub instance_hash: String,
    pub num_jobs: i32,
    pub num_vehicles: i32,
    pub algorithm: String,
    pub use_routing: Option<bool>,
    pub problem_json: JsonValue,
    pub solution_json: Option<JsonValue>,
    pub solve_time_ms: Option<i32>,
    pub total_cost: Option<f32>,
    pub total_distance_km: Option<f32>,
    pub total_duration_minutes: Option<i32>,
    pub unassigned_count: Option<i32>,
    pub metadata: Option<JsonValue>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = vrp_instances)]
pub struct NewVrpInstance {
    pub instance_hash: String,
    pub num_jobs: i32,
    pub num_vehicles: i32,
    pub algorithm: String,
    pub use_routing: Option<bool>,
    pub problem_json: JsonValue,
    pub solution_json: Option<JsonValue>,
    pub solve_time_ms: Option<i32>,
    pub total_cost: Option<f32>,
    pub total_distance_km: Option<f32>,
    pub total_duration_minutes: Option<i32>,
    pub unassigned_count: Option<i32>,
    pub metadata: Option<JsonValue>,
}

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = traffic_observations)]
pub struct TrafficObservation {
    pub id: i64,
    pub timestamp: DateTime<Utc>,
    pub road_segment_hash: String,
    pub distance_km: f32,
    pub duration_seconds: i32,
    pub speed_kmh: f32,
    pub congestion_level: Option<i16>,
    pub source: Option<String>,
    pub weather_condition: Option<String>,
    pub metadata: Option<JsonValue>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = traffic_observations)]
pub struct NewTrafficObservation {
    pub timestamp: DateTime<Utc>,
    pub road_segment_hash: String,
    pub distance_km: f32,
    pub duration_seconds: i32,
    pub speed_kmh: f32,
    pub congestion_level: Option<i16>,
    pub source: Option<String>,
    pub weather_condition: Option<String>,
    pub metadata: Option<JsonValue>,
}

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = ml_models)]
pub struct MlModel {
    pub id: i64,
    pub model_type: String,
    pub model_name: String,
    pub version: String,
    pub file_path: String,
    pub training_samples: Option<i32>,
    pub validation_accuracy: Option<f32>,
    pub metrics: Option<JsonValue>,
    pub hyperparameters: Option<JsonValue>,
    pub is_active: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = ml_models)]
pub struct NewMlModel {
    pub model_type: String,
    pub model_name: String,
    pub version: String,
    pub file_path: String,
    pub training_samples: Option<i32>,
    pub validation_accuracy: Option<f32>,
    pub metrics: Option<JsonValue>,
    pub hyperparameters: Option<JsonValue>,
    pub is_active: Option<bool>,
}

#[derive(Queryable, Selectable, Debug, Serialize, Deserialize)]
#[diesel(table_name = osm_nodes)]
pub struct OsmNode {
    pub id: i64,
    pub osm_id: i64,
    pub tags: Option<JsonValue>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = osm_nodes)]
pub struct NewOsmNode {
    pub osm_id: i64,
    pub tags: Option<JsonValue>,
}

#[derive(Queryable, Selectable, Debug, Serialize, Deserialize)]
#[diesel(table_name = osm_edges)]
pub struct OsmEdge {
    pub id: i64,
    pub osm_way_id: i64,
    pub from_node_id: Option<i64>,
    pub to_node_id: Option<i64>,
    pub distance_meters: f32,
    pub duration_seconds: i32,
    pub road_type: Option<String>,
    pub max_speed_kmh: Option<i16>,
    pub oneway: Option<bool>,
    pub tags: Option<JsonValue>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Insertable, Debug, Serialize, Deserialize)]
#[diesel(table_name = osm_edges)]
pub struct NewOsmEdge {
    pub osm_way_id: i64,
    pub from_node_id: Option<i64>,
    pub to_node_id: Option<i64>,
    pub distance_meters: f32,
    pub duration_seconds: i32,
    pub road_type: Option<String>,
    pub max_speed_kmh: Option<i16>,
    pub oneway: Option<bool>,
    pub tags: Option<JsonValue>,
}
