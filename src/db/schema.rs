diesel::table! {
    driver_feedback (id) {
        id -> Int8,
        route_id -> Varchar,
        vehicle_id -> Int4,
        driver_id -> Nullable<Varchar>,
        rating -> Nullable<Int2>,
        issues -> Nullable<Jsonb>,
        comments -> Nullable<Text>,
        completion_time_minutes -> Nullable<Int4>,
        fuel_consumed_liters -> Nullable<Float4>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    ml_models (id) {
        id -> Int8,
        model_type -> Varchar,
        model_name -> Varchar,
        version -> Varchar,
        file_path -> Varchar,
        training_samples -> Nullable<Int4>,
        validation_accuracy -> Nullable<Float4>,
        metrics -> Nullable<Jsonb>,
        hyperparameters -> Nullable<Jsonb>,
        is_active -> Nullable<Bool>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    osm_edges (id) {
        id -> Int8,
        osm_way_id -> Int8,
        from_node_id -> Nullable<Int8>,
        to_node_id -> Nullable<Int8>,
        distance_meters -> Float4,
        duration_seconds -> Int4,
        road_type -> Nullable<Varchar>,
        max_speed_kmh -> Nullable<Int2>,
        oneway -> Nullable<Bool>,
        tags -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    osm_nodes (id) {
        id -> Int8,
        osm_id -> Int8,
        tags -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    route_telemetry (id) {
        id -> Int8,
        route_id -> Varchar,
        vehicle_id -> Int4,
        job_id -> Nullable<Varchar>,
        timestamp -> Timestamptz,
        speed_kmh -> Nullable<Float4>,
        heading -> Nullable<Float4>,
        status -> Nullable<Varchar>,
        metadata -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    traffic_observations (id) {
        id -> Int8,
        timestamp -> Timestamptz,
        road_segment_hash -> Varchar,
        distance_km -> Float4,
        duration_seconds -> Int4,
        speed_kmh -> Float4,
        congestion_level -> Nullable<Int2>,
        source -> Nullable<Varchar>,
        weather_condition -> Nullable<Varchar>,
        metadata -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    vrp_instances (id) {
        id -> Int8,
        instance_hash -> Varchar,
        num_jobs -> Int4,
        num_vehicles -> Int4,
        algorithm -> Varchar,
        use_routing -> Nullable<Bool>,
        problem_json -> Jsonb,
        solution_json -> Nullable<Jsonb>,
        solve_time_ms -> Nullable<Int4>,
        total_cost -> Nullable<Float4>,
        total_distance_km -> Nullable<Float4>,
        total_duration_minutes -> Nullable<Int4>,
        unassigned_count -> Nullable<Int4>,
        metadata -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    weather_history (id) {
        id -> Int8,
        timestamp -> Timestamptz,
        temp_celsius -> Nullable<Float4>,
        condition -> Nullable<Varchar>,
        precipitation_mm -> Nullable<Float4>,
        wind_speed_kmh -> Nullable<Float4>,
        humidity_percent -> Nullable<Int2>,
        visibility_km -> Nullable<Float4>,
        metadata -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::joinable!(osm_edges -> osm_nodes (from_node_id));

diesel::allow_tables_to_appear_in_same_query!(
    driver_feedback,
    ml_models,
    osm_edges,
    osm_nodes,
    route_telemetry,
    traffic_observations,
    vrp_instances,
    weather_history,
);
