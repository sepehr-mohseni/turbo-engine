use crate::models::input::{Vehicle, Job, Shipment, Input};

pub fn job_matches_vehicle_depot(job: &Job, vehicle: &Vehicle) -> bool {
    match (&job.depot_id, &vehicle.depot_id) {
        (None, None) => true,
        (Some(job_depot), Some(vehicle_depot)) => job_depot == vehicle_depot,
        (None, Some(_)) => true,
        (Some(_), None) => true,
    }
}

pub fn shipment_matches_vehicle_depot(shipment: &Shipment, vehicle: &Vehicle) -> bool {
    match (&shipment.depot_id, &vehicle.depot_id) {
        (None, None) => true,
        (Some(shipment_depot), Some(vehicle_depot)) => shipment_depot == vehicle_depot,
        (None, Some(_)) => true,
        (Some(_), None) => true,
    }
}

pub fn can_move_job_between_vehicles(
    job_id: u64,
    input: &Input,
    from_vehicle_id: u64,
    to_vehicle_id: u64,
) -> bool {
    if from_vehicle_id == to_vehicle_id {
        return true;
    }

    let job = input.jobs.iter().find(|j| j.id == job_id);
    let to_vehicle = input.vehicles.iter().find(|v| v.id == to_vehicle_id);

    match (job, to_vehicle) {
        (Some(j), Some(v)) => job_matches_vehicle_depot(j, v),
        _ => false,
    }
}

pub fn vehicles_share_depot(input: &Input, vehicle_id_1: u64, vehicle_id_2: u64) -> bool {
    let v1 = input.vehicles.iter().find(|v| v.id == vehicle_id_1);
    let v2 = input.vehicles.iter().find(|v| v.id == vehicle_id_2);

    match (v1, v2) {
        (Some(vehicle1), Some(vehicle2)) => match (&vehicle1.depot_id, &vehicle2.depot_id) {
            (None, None) => true,
            (Some(d1), Some(d2)) => d1 == d2,
            (None, Some(_)) => true,
            (Some(_), None) => true,
        },
        _ => false,
    }
}

/// Add start and end depot steps to a route
pub fn add_depot_steps(
    route: &mut crate::models::solution::RouteState,
    vehicle: &Vehicle,
    matrices: &std::collections::HashMap<String, crate::utils::matrix::MatrixSet>,
) -> crate::Result<()> {
    use crate::models::input::StepType;
    use crate::models::solution::RouteStep;
    
    // Get matrix for this vehicle profile
    let matrix = matrices
        .get(&vehicle.profile)
        .ok_or_else(|| crate::Error::InvalidInput(format!("Matrix not found for profile: {}", vehicle.profile)))?;
    
    // Add start depot step if vehicle has start location
    if vehicle.start_index.is_some() {
        let start_idx = vehicle.start_index.unwrap();
        let start_time = vehicle.time_window.as_ref().map_or(0, |tw| tw.0);
        let start_step = RouteStep {
            step_type: StepType::Start,
            job_id: None,
            location_index: Some(start_idx),
            arrival_time: start_time,
            service_start: start_time,
            service_end: start_time,
            setup_time: 0,
            service_time: 0,
            waiting_time: 0,
            load_before: vec![0; vehicle.capacity.as_ref().map_or(0, |c| c.len())],
            load_after: vec![0; vehicle.capacity.as_ref().map_or(0, |c| c.len())],
            distance_from_prev: 0,
            duration_from_prev: 0,
        };
        route.steps.insert(0, start_step);
    }
    
    // Update all job steps to have correct distance/duration from previous location
    for i in 1..route.steps.len() {
        let prev_idx = route.steps[i - 1].location_index
            .ok_or_else(|| crate::Error::Internal("Previous step has no location_index".to_string()))?;
        let curr_idx = route.steps[i].location_index
            .ok_or_else(|| crate::Error::Internal("Current step has no location_index".to_string()))?;
        
        let distance = matrix.distance(prev_idx, curr_idx)?;
        let duration = matrix.duration(prev_idx, curr_idx)?;
        
        route.steps[i].distance_from_prev = distance;
        route.steps[i].duration_from_prev = duration;
        
        // Update arrival time
        let prev_departure = route.steps[i - 1].service_end;
        route.steps[i].arrival_time = prev_departure + duration;
        route.steps[i].service_start = route.steps[i].arrival_time;
        route.steps[i].service_end = route.steps[i].service_start + route.steps[i].service_time;
    }
    
    // Add end depot step if vehicle has end location
    if vehicle.end_index.is_some() && !route.steps.is_empty() {
        let end_idx = vehicle.end_index.unwrap();
        let last_idx = route.steps.last().unwrap().location_index
            .ok_or_else(|| crate::Error::Internal("Last step has no location_index".to_string()))?;
        
        let distance = matrix.distance(last_idx, end_idx)?;
        let duration = matrix.duration(last_idx, end_idx)?;
        let last_departure = route.steps.last().unwrap().service_end;
        
        let end_step = RouteStep {
            step_type: StepType::End,
            job_id: None,
            location_index: Some(end_idx),
            arrival_time: last_departure + duration,
            service_start: last_departure + duration,
            service_end: last_departure + duration,
            setup_time: 0,
            service_time: 0,
            waiting_time: 0,
            load_before: route.steps.last().unwrap().load_after.clone(),
            load_after: route.steps.last().unwrap().load_after.clone(),
            distance_from_prev: distance,
            duration_from_prev: duration,
        };
        route.steps.push(end_step);
    }
    
    Ok(())
}
