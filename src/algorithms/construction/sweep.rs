use crate::models::input::{Input, StepType};
use crate::models::solution::{Solution, RouteState, RouteStep};
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;

pub struct SweepConstructor;

impl SweepConstructor {
    pub fn new() -> Self {
        Self
    }

    pub fn build(&self, input: &Input, matrices: &HashMap<String, MatrixSet>) -> Result<Solution> {
        if input.jobs.is_empty() {
            let mut solution = Solution {
                routes: Vec::new(),
                unassigned: Vec::new(),
                cost: 0,
            };
            solution.calculate_total_cost();
            return Ok(solution);
        }

        let depot_loc = if !input.vehicles.is_empty() && input.vehicles[0].start_index.is_some() {
            input.vehicles[0].start_index.unwrap()
        } else {
            0
        };

        let mut jobs_with_angles: Vec<(usize, f64)> = input
            .jobs
            .iter()
            .enumerate()
            .map(|(idx, job)| {
                let job_loc = job.location_index.unwrap_or(0);
                let dx = (job_loc as f64) - (depot_loc as f64);
                let dy = (job_loc as f64 % 10.0) - (depot_loc as f64 % 10.0);
                let angle = dy.atan2(dx);
                (idx, angle)
            })
            .collect();

        jobs_with_angles.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        // Use first vehicle's profile, defaulting to "car" if no vehicles
        let profile = if !input.vehicles.is_empty() {
            &input.vehicles[0].profile
        } else {
            "car"
        };
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        let mut routes = Vec::new();
        let mut current_route = RouteState::new(1);
        let mut current_load = 0;
        let vehicle_capacity = if !input.vehicles.is_empty() {
            input.vehicles[0].capacity.as_ref().and_then(|c| c.first().copied()).unwrap_or(100)
        } else {
            100
        };

        for (job_idx, _) in jobs_with_angles {
            let job = &input.jobs[job_idx];
            let job_demand = job.delivery.as_ref().and_then(|d| d.first().copied()).unwrap_or(0);

            if current_load + job_demand > vehicle_capacity && !current_route.steps.is_empty() {
                routes.push(current_route);
                current_route = RouteState::new((routes.len() + 1) as u64);
                current_load = 0;
            }

            current_route.steps.push(RouteStep {
                step_type: StepType::Job,
                job_id: Some(job.id),
                location_index: job.location_index.or(Some(0)),
                arrival_time: 0,
                service_start: 0,
                service_end: 0,
                setup_time: 0,
                service_time: job.service,
                waiting_time: 0,
                load_before: vec![current_load],
                load_after: vec![current_load + job_demand],
                distance_from_prev: 0,
                duration_from_prev: 0,
            });

            current_load += job_demand;
        }

        if !current_route.steps.is_empty() {
            routes.push(current_route);
        }

        for route in &mut routes {
            for i in 0..route.steps.len() {
                let from_loc = if i == 0 {
                    depot_loc
                } else {
                    route.steps[i - 1].location_index.unwrap_or(0)
                };
                let to_loc = route.steps[i].location_index.unwrap_or(0);
                
                route.steps[i].distance_from_prev = matrix.distance(from_loc, to_loc)?;
                route.steps[i].duration_from_prev = matrix.duration(from_loc, to_loc)?;
            }
        }

        let mut solution = Solution {
            routes,
            unassigned: Vec::new(),
            cost: 0,
        };
        solution.calculate_total_cost();
        Ok(solution)
    }
}
