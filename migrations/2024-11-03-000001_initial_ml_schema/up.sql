-- Create PostGIS extension for geospatial queries
CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE route_telemetry (
    id BIGSERIAL PRIMARY KEY,
    route_id VARCHAR(100) NOT NULL,
    vehicle_id INTEGER NOT NULL,
    job_id VARCHAR(100),
    timestamp TIMESTAMPTZ NOT NULL,
    location GEOGRAPHY(POINT, 4326) NOT NULL,
    speed_kmh REAL,
    heading REAL,
    status VARCHAR(50),
    metadata JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_route_telemetry_route_id ON route_telemetry (route_id, timestamp DESC);
CREATE INDEX idx_route_telemetry_vehicle_id ON route_telemetry (vehicle_id, timestamp DESC);
CREATE INDEX idx_route_telemetry_location ON route_telemetry USING GIST (location);
CREATE INDEX idx_route_telemetry_timestamp ON route_telemetry (timestamp DESC);

-- Driver feedback for route quality scoring
CREATE TABLE driver_feedback (
    id BIGSERIAL PRIMARY KEY,
    route_id VARCHAR(100) NOT NULL,
    vehicle_id INTEGER NOT NULL,
    driver_id VARCHAR(100),
    rating SMALLINT CHECK (rating BETWEEN 1 AND 5),
    issues JSONB,
    comments TEXT,
    completion_time_minutes INTEGER,
    fuel_consumed_liters REAL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_driver_feedback_route_id ON driver_feedback (route_id);
CREATE INDEX idx_driver_feedback_rating ON driver_feedback (rating);
CREATE INDEX idx_driver_feedback_created_at ON driver_feedback (created_at DESC);

-- VRP problem instances and solutions for ML training
CREATE TABLE vrp_instances (
    id BIGSERIAL PRIMARY KEY,
    instance_hash VARCHAR(64) UNIQUE NOT NULL,
    num_jobs INTEGER NOT NULL,
    num_vehicles INTEGER NOT NULL,
    algorithm VARCHAR(50) NOT NULL,
    use_routing BOOLEAN DEFAULT FALSE,
    problem_json JSONB NOT NULL,
    solution_json JSONB,
    solve_time_ms INTEGER,
    total_cost REAL,
    total_distance_km REAL,
    total_duration_minutes INTEGER,
    unassigned_count INTEGER,
    metadata JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_vrp_instances_hash ON vrp_instances (instance_hash);
CREATE INDEX idx_vrp_instances_size ON vrp_instances (num_jobs, num_vehicles);
CREATE INDEX idx_vrp_instances_algorithm ON vrp_instances (algorithm);
CREATE INDEX idx_vrp_instances_created_at ON vrp_instances (created_at DESC);

-- Traffic observations for traffic prediction ML
CREATE TABLE traffic_observations (
    id BIGSERIAL PRIMARY KEY,
    timestamp TIMESTAMPTZ NOT NULL,
    road_segment_hash VARCHAR(64) NOT NULL,
    from_location GEOGRAPHY(POINT, 4326) NOT NULL,
    to_location GEOGRAPHY(POINT, 4326) NOT NULL,
    distance_km REAL NOT NULL,
    duration_seconds INTEGER NOT NULL,
    speed_kmh REAL NOT NULL,
    congestion_level SMALLINT CHECK (congestion_level BETWEEN 0 AND 4),
    source VARCHAR(50),
    weather_condition VARCHAR(50),
    metadata JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_traffic_segment ON traffic_observations (road_segment_hash, timestamp DESC);
CREATE INDEX idx_traffic_locations ON traffic_observations USING GIST (from_location);
CREATE INDEX idx_traffic_timestamp ON traffic_observations (timestamp DESC);

-- Weather history for weather impact analysis
CREATE TABLE weather_history (
    id BIGSERIAL PRIMARY KEY,
    timestamp TIMESTAMPTZ NOT NULL,
    location GEOGRAPHY(POINT, 4326) NOT NULL,
    temp_celsius REAL,
    condition VARCHAR(50),
    precipitation_mm REAL,
    wind_speed_kmh REAL,
    humidity_percent SMALLINT,
    visibility_km REAL,
    metadata JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_weather_location ON weather_history USING GIST (location);
CREATE INDEX idx_weather_timestamp ON weather_history (timestamp DESC);
CREATE INDEX idx_weather_condition ON weather_history (condition, timestamp DESC);

-- OSM road network (if we store it in DB)
CREATE TABLE osm_nodes (
    id BIGSERIAL PRIMARY KEY,
    osm_id BIGINT UNIQUE NOT NULL,
    location GEOGRAPHY(POINT, 4326) NOT NULL,
    tags JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_osm_nodes_osm_id ON osm_nodes (osm_id);
CREATE INDEX idx_osm_nodes_location ON osm_nodes USING GIST (location);

CREATE TABLE osm_edges (
    id BIGSERIAL PRIMARY KEY,
    osm_way_id BIGINT NOT NULL,
    from_node_id BIGINT REFERENCES osm_nodes(osm_id),
    to_node_id BIGINT REFERENCES osm_nodes(osm_id),
    distance_meters REAL NOT NULL,
    duration_seconds INTEGER NOT NULL,
    road_type VARCHAR(50),
    max_speed_kmh SMALLINT,
    oneway BOOLEAN DEFAULT FALSE,
    geometry GEOGRAPHY(LINESTRING, 4326),
    tags JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_osm_edges_way_id ON osm_edges (osm_way_id);
CREATE INDEX idx_osm_edges_from_node ON osm_edges (from_node_id);
CREATE INDEX idx_osm_edges_to_node ON osm_edges (to_node_id);
CREATE INDEX idx_osm_edges_road_type ON osm_edges (road_type);
CREATE INDEX idx_osm_edges_geometry ON osm_edges USING GIST (geometry);

-- ML model metadata and versioning
CREATE TABLE ml_models (
    id BIGSERIAL PRIMARY KEY,
    model_type VARCHAR(50) NOT NULL,
    model_name VARCHAR(100) NOT NULL,
    version VARCHAR(50) NOT NULL,
    file_path VARCHAR(500) NOT NULL,
    training_samples INTEGER,
    validation_accuracy REAL,
    metrics JSONB,
    hyperparameters JSONB,
    is_active BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(model_type, version)
);

CREATE INDEX idx_ml_models_type ON ml_models (model_type, is_active);
CREATE INDEX idx_ml_models_created_at ON ml_models (created_at DESC);
