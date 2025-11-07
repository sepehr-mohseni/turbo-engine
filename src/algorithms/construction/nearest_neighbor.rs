use crate::models::solution::{Solution, RouteState, RouteStep, UnassignedJob, UnassignedReason};
use crate::models::input::{Input, StepType};
use crate::utils::matrix::MatrixSet;
use crate::utils::depot::job_matches_vehicle_depot;
use crate::Result;

pub struct NearestNeighborConstructor;

impl NearestNeighborConstructor {
    pub fn construct(input: &Input, matrices: &std::collections::HashMap<String, MatrixSet>) -> Result<Solution> {
        let mut solution = Solution::empty();
        
        for vehicle in &input.vehicles {
            let route = RouteState::new(vehicle.id);
            solution.routes.push(route);
        }

        let mut assigned = vec![false; input.jobs.len()];
        
        for (vehicle_idx, vehicle) in input.vehicles.iter().enumerate() {
            let profile = &vehicle.profile;
            let matrix = matrices.get(profile)
                .ok_or_else(|| crate::Error::MatrixError(format!("No matrix for profile {}", profile)))?;

            let start_idx = vehicle.start_index
                .ok_or_else(|| crate::Error::InvalidInput("Vehicle must have start_index".to_string()))?;

            let mut current_location = start_idx;
            let mut current_time = vehicle.time_window.map(|tw| tw.start()).unwrap_or(0);
            let mut current_load = vec![0u32; vehicle.capacity.as_ref().map(|c| c.len()).unwrap_or(0)];

            loop {
                let mut best_job_idx = None;
                let mut best_distance = u64::MAX;

                for (job_idx, job) in input.jobs.iter().enumerate() {
                    if assigned[job_idx] {
                        continue;
                    }

                    if !job_matches_vehicle_depot(job, vehicle) {
                        continue;
                    }

                    if !job.skills.iter().all(|s| vehicle.skills.contains(s)) {
                        continue;
                    }

                    if let (Some(capacity), Some(delivery)) = (&vehicle.capacity, &job.delivery) {
                        let mut would_exceed = false;
                        for (i, &del) in delivery.iter().enumerate() {
                            if current_load.get(i).unwrap_or(&0) + del > *capacity.get(i).unwrap_or(&u32::MAX) {
                                would_exceed = true;
                                break;
                            }
                        }
                        if would_exceed {
                            continue;
                        }
                    }

                    let job_idx_loc = job.location_index
                        .ok_or_else(|| crate::Error::InvalidInput("Job must have location_index".to_string()))?;

                    let distance = matrix.distance(current_location, job_idx_loc)?;
                    if distance < best_distance {
                        best_distance = distance;
                        best_job_idx = Some(job_idx);
                    }
                }

                if best_job_idx.is_none() {
                    break;
                }

                let job_idx = best_job_idx.unwrap();
                let job = &input.jobs[job_idx];
                let job_loc = job.location_index.unwrap();

                let duration = matrix.duration(current_location, job_loc)?;
                let arrival_time = current_time + duration;
                
                if let Some(delivery) = &job.delivery {
                    for (i, &del) in delivery.iter().enumerate() {
                        if i < current_load.len() {
                            current_load[i] += del;
                        }
                    }
                }

                let step = RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: Some(job_loc),
                    arrival_time,
                    service_start: arrival_time,
                    service_end: arrival_time + job.service,
                    setup_time: job.setup,
                    service_time: job.service,
                    waiting_time: 0,
                    load_before: current_load.clone(),
                    load_after: current_load.clone(),
                    distance_from_prev: best_distance,
                    duration_from_prev: duration,
                };

                solution.routes[vehicle_idx].steps.push(step);
                assigned[job_idx] = true;
                current_location = job_loc;
                current_time = arrival_time + job.service;
            }
        }

        for (job_idx, job) in input.jobs.iter().enumerate() {
            if !assigned[job_idx] {
                solution.unassigned.push(UnassignedJob {
                    job_id: job.id,
                    reason: UnassignedReason::NoFeasiblePosition,
                });
            }
        }

        solution.calculate_total_cost();
        Ok(solution)
    }
}

