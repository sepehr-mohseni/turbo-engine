use crate::models::solution::{Solution, RouteState, RouteStep, UnassignedJob, UnassignedReason};
use crate::models::input::{Input, StepType};
use crate::utils::matrix::MatrixSet;
use crate::utils::depot::job_matches_vehicle_depot;
use crate::solver::constraints;
use crate::Result;
use ordered_float::OrderedFloat;

pub struct SavingsConstructor;

#[derive(Debug, Clone)]
struct Saving {
    job_i: usize,
    job_j: usize,
    value: OrderedFloat<f64>,
}

impl SavingsConstructor {
    pub fn construct(
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
    ) -> Result<Solution> {
        let mut solution = Solution::empty();

        let mut job_to_route: Vec<Option<usize>> = vec![None; input.jobs.len()];

        for (job_idx, job) in input.jobs.iter().enumerate() {
            let mut assigned = false;
            for (route_idx, vehicle) in input.vehicles.iter().enumerate() {
                if !job_matches_vehicle_depot(job, vehicle) {
                    continue;
                }

                if constraints::check_skills(&vehicle.skills, &job.skills) {
                    while solution.routes.len() <= route_idx {
                        solution.routes.push(RouteState::new(vehicle.id));
                    }

                    if let (Some(capacity), Some(delivery)) = (&vehicle.capacity, &job.delivery) {
                        if !constraints::check_capacity(&vec![0; capacity.len()], delivery, capacity) {
                            continue;
                        }
                    }

                    Self::add_job_to_route(job_idx, route_idx, input, matrices, &mut solution)?;
                    job_to_route[job_idx] = Some(route_idx);
                    assigned = true;
                    break;
                }
            }

            if !assigned {
                solution.unassigned.push(UnassignedJob {
                    job_id: job.id,
                    reason: UnassignedReason::NoVehicleWithSkills,
                });
            }
        }

        let mut savings = Vec::new();
        for i in 0..input.jobs.len() {
            for j in (i + 1)..input.jobs.len() {
                if job_to_route[i].is_none() || job_to_route[j].is_none() {
                    continue;
                }
                if job_to_route[i] == job_to_route[j] {
                    continue;
                }

                if let Ok(saving_value) = Self::calculate_saving(i, j, input, matrices) {
                    savings.push(Saving {
                        job_i: i,
                        job_j: j,
                        value: OrderedFloat(saving_value),
                    });
                }
            }
        }

        savings.sort_by(|a, b| b.value.cmp(&a.value));

        for saving in savings {
            let route_i = job_to_route[saving.job_i];
            let route_j = job_to_route[saving.job_j];

            if route_i.is_none() || route_j.is_none() {
                continue;
            }
            if route_i == route_j {
                continue;
            }

            let route_i_idx = route_i.unwrap();
            let route_j_idx = route_j.unwrap();

            if Self::can_merge_routes(route_i_idx, route_j_idx, input, &solution) {
                Self::merge_routes(route_i_idx, route_j_idx, &mut solution, &mut job_to_route);
            }
        }

        solution.routes.retain(|r| !r.is_empty());

        solution.calculate_total_cost();
        Ok(solution)
    }

    fn calculate_saving(
        i: usize,
        j: usize,
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
    ) -> Result<f64> {
        let job_i = &input.jobs[i];
        let job_j = &input.jobs[j];

        let loc_i = job_i.location_index.ok_or_else(|| {
            crate::Error::InvalidInput("Job missing location_index".to_string())
        })?;
        let loc_j = job_j.location_index.ok_or_else(|| {
            crate::Error::InvalidInput("Job missing location_index".to_string())
        })?;

        let vehicle = &input.vehicles[0];
        let matrix = matrices.get(&vehicle.profile).ok_or_else(|| {
            crate::Error::MatrixError(format!("No matrix for profile {}", vehicle.profile))
        })?;

        let depot = vehicle.start_index.unwrap_or(0);

        let dist_depot_i = matrix.duration(depot, loc_i)? as f64;
        let dist_depot_j = matrix.duration(depot, loc_j)? as f64;
        let dist_i_j = matrix.duration(loc_i, loc_j)? as f64;

        Ok(dist_depot_i + dist_depot_j - dist_i_j)
    }

    fn can_merge_routes(
        route_i: usize,
        route_j: usize,
        input: &Input,
        solution: &Solution,
    ) -> bool {
        let r_i = &solution.routes[route_i];
        let r_j = &solution.routes[route_j];

        if r_i.vehicle_id != r_j.vehicle_id {
            return false;
        }

        let vehicle = input
            .vehicles
            .iter()
            .find(|v| v.id == r_i.vehicle_id)
            .unwrap();

        if let Some(capacity) = &vehicle.capacity {
            for dim in 0..capacity.len() {
                let load_i = r_i.load_at_steps.last().map(|l| l.get(dim).unwrap_or(&0)).unwrap_or(&0);
                let load_j = r_j.load_at_steps.last().map(|l| l.get(dim).unwrap_or(&0)).unwrap_or(&0);
                if load_i + load_j > capacity[dim] {
                    return false;
                }
            }
        }

        if let Some(max_tasks) = vehicle.max_tasks {
            if r_i.task_count() + r_j.task_count() > max_tasks {
                return false;
            }
        }

        true
    }

    fn merge_routes(
        route_i: usize,
        route_j: usize,
        solution: &mut Solution,
        job_to_route: &mut [Option<usize>],
    ) {
        let steps_j = solution.routes[route_j].steps.clone();
        solution.routes[route_i].steps.extend(steps_j);

        solution.routes[route_i].duration += solution.routes[route_j].duration;
        solution.routes[route_i].distance += solution.routes[route_j].distance;
        solution.routes[route_i].service_time += solution.routes[route_j].service_time;

        solution.routes[route_j].steps.clear();

        for job_idx in 0..job_to_route.len() {
            if job_to_route[job_idx] == Some(route_j) {
                job_to_route[job_idx] = Some(route_i);
            }
        }
    }

    fn add_job_to_route(
        job_idx: usize,
        route_idx: usize,
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
        solution: &mut Solution,
    ) -> Result<()> {
        let job = &input.jobs[job_idx];
        let vehicle = &input.vehicles[route_idx];
        let job_loc = job.location_index.unwrap();

        let matrix = matrices.get(&vehicle.profile).unwrap();

        let prev_loc = if solution.routes[route_idx].steps.is_empty() {
            vehicle.start_index.unwrap_or(0)
        } else {
            solution.routes[route_idx].steps.last().unwrap().location_index.unwrap_or(0)
        };

        let duration = matrix.duration(prev_loc, job_loc)?;
        let distance = matrix.distance(prev_loc, job_loc)?;
        let arrival_time = if solution.routes[route_idx].steps.is_empty() {
            vehicle.time_window.map(|tw| tw.start()).unwrap_or(0) + duration
        } else {
            solution.routes[route_idx].steps.last().unwrap().service_end + duration
        };

        let mut current_load = if solution.routes[route_idx].steps.is_empty() {
            vec![0u32; vehicle.capacity.as_ref().map(|c| c.len()).unwrap_or(0)]
        } else {
            solution.routes[route_idx].steps.last().unwrap().load_after.clone()
        };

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
            distance_from_prev: distance,
            duration_from_prev: duration,
        };

        solution.routes[route_idx].steps.push(step);
        solution.routes[route_idx].duration += duration;
        solution.routes[route_idx].distance += distance;
        solution.routes[route_idx].service_time += job.service;

        Ok(())
    }
}

