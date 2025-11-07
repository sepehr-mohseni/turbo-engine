use crate::models::input::VehicleCosts;

pub fn calculate_segment_cost(
    duration: u64,
    distance: u64,
    costs: &VehicleCosts,
) -> u64 {
    let time_cost = (duration as f64 * costs.per_hour as f64 / 3600.0) as u64;
    let distance_cost = (distance as f64 * costs.per_km as f64 / 1000.0) as u64;
    
    time_cost + distance_cost
}

pub fn calculate_route_cost(
    duration: u64,
    distance: u64,
    costs: &VehicleCosts,
    is_used: bool,
) -> u64 {
    if !is_used {
        return 0;
    }
    
    let segment_cost = calculate_segment_cost(duration, distance, costs);
    costs.fixed + segment_cost
}

pub fn calculate_cost_delta(
    old_duration: u64,
    new_duration: u64,
    old_distance: u64,
    new_distance: u64,
    costs: &VehicleCosts,
) -> i64 {
    let old_cost = calculate_segment_cost(old_duration, old_distance, costs);
    let new_cost = calculate_segment_cost(new_duration, new_distance, costs);
    new_cost as i64 - old_cost as i64
}

