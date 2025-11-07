use crate::models::solution::{Solution, RouteState, RouteStep, UnassignedJob, UnassignedReason};
use crate::models::input::{Input, StepType};
use crate::utils::matrix::MatrixSet;
use crate::utils::depot::job_matches_vehicle_depot;
use crate::solver::constraints;
use crate::Result;

pub struct InsertionConstructor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertionType {
    Cheapest,
    Regret,
}

impl InsertionConstructor {
    pub fn construct(
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
    ) -> Result<Solution> {
        Self::construct_with_type(input, matrices, InsertionType::Regret)
    }

    pub fn construct_with_type(
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
        insertion_type: InsertionType,
    ) -> Result<Solution> {
        let mut solution = Solution::empty();

        for vehicle in &input.vehicles {
            let route = RouteState::new(vehicle.id);
            solution.routes.push(route);
        }

        let mut unassigned_jobs: Vec<usize> = (0..input.jobs.len()).collect();

        while !unassigned_jobs.is_empty() {
            let best_insertion = match insertion_type {
                InsertionType::Cheapest => {
                    Self::find_cheapest_insertion(&unassigned_jobs, input, matrices, &solution)?
                }
                InsertionType::Regret => {
                    Self::find_regret_insertion(&unassigned_jobs, input, matrices, &solution)?
                }
            };

            if let Some((job_idx, route_idx, position, _cost_delta)) = best_insertion {
                Self::insert_job(job_idx, route_idx, position, input, matrices, &mut solution)?;
                unassigned_jobs.retain(|&idx| idx != job_idx);
            } else {
                break;
            }
        }

        for job_idx in unassigned_jobs {
            solution.unassigned.push(UnassignedJob {
                job_id: input.jobs[job_idx].id,
                reason: UnassignedReason::NoFeasiblePosition,
            });
        }

        solution.calculate_total_cost();
        Ok(solution)
    }

    fn find_cheapest_insertion(
        unassigned: &[usize],
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
        solution: &Solution,
    ) -> Result<Option<(usize, usize, usize, i64)>> {
        let mut best: Option<(usize, usize, usize, i64)> = None;

        for &job_idx in unassigned {
            let job = &input.jobs[job_idx];

            for (route_idx, route) in solution.routes.iter().enumerate() {
                let vehicle = &input.vehicles[route_idx];

                if !job_matches_vehicle_depot(job, vehicle) {
                    continue;
                }

                if !constraints::check_skills(&vehicle.skills, &job.skills) {
                    continue;
                }

                for position in 0..=route.steps.len() {
                    if let Ok(cost_delta) = Self::calculate_insertion_cost(
                        job_idx,
                        route_idx,
                        position,
                        input,
                        matrices,
                        solution,
                    ) {
                        if best.is_none() || cost_delta < best.unwrap().3 {
                            best = Some((job_idx, route_idx, position, cost_delta));
                        }
                    }
                }
            }
        }

        Ok(best)
    }

    fn find_regret_insertion(
        unassigned: &[usize],
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
        solution: &Solution,
    ) -> Result<Option<(usize, usize, usize, i64)>> {
        let mut best: Option<(usize, usize, usize, i64, i64)> = None;

        for &job_idx in unassigned {
            let job = &input.jobs[job_idx];
            let mut insertion_costs = Vec::new();

            for (route_idx, route) in solution.routes.iter().enumerate() {
                let vehicle = &input.vehicles[route_idx];

                if !job_matches_vehicle_depot(job, vehicle) {
                    continue;
                }

                if !constraints::check_skills(&vehicle.skills, &job.skills) {
                    continue;
                }

                for position in 0..=route.steps.len() {
                    if let Ok(cost_delta) = Self::calculate_insertion_cost(
                        job_idx,
                        route_idx,
                        position,
                        input,
                        matrices,
                        solution,
                    ) {
                        insertion_costs.push((route_idx, position, cost_delta));
                    }
                }
            }

            if insertion_costs.is_empty() {
                continue;
            }

            insertion_costs.sort_by_key(|&(_, _, cost)| cost);

            let best_cost = insertion_costs[0].2;
            let second_best_cost = if insertion_costs.len() > 1 {
                insertion_costs[1].2
            } else {
                best_cost + 10000
            };

            let regret = second_best_cost - best_cost;

            if best.is_none() || regret > best.unwrap().4 {
                let (route_idx, position, cost) = insertion_costs[0];
                best = Some((job_idx, route_idx, position, cost, regret));
            }
        }

        Ok(best.map(|(j, r, p, c, _)| (j, r, p, c)))
    }

    fn calculate_insertion_cost(
        job_idx: usize,
        route_idx: usize,
        position: usize,
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
        solution: &Solution,
    ) -> Result<i64> {
        let job = &input.jobs[job_idx];
        let vehicle = &input.vehicles[route_idx];
        let route = &solution.routes[route_idx];

        let job_loc = job
            .location_index
            .ok_or_else(|| crate::Error::InvalidInput("Job missing location_index".to_string()))?;

        let matrix = matrices
            .get(&vehicle.profile)
            .ok_or_else(|| crate::Error::MatrixError(format!("No matrix for profile {}", vehicle.profile)))?;

        if let (Some(capacity), Some(delivery)) = (&vehicle.capacity, &job.delivery) {
            let current_load = vec![0u32; capacity.len()];
            if !constraints::check_capacity(&current_load, delivery, capacity) {
                return Err(crate::Error::ConstraintViolation("Capacity exceeded".to_string()));
            }
        }

        let cost_delta;

        if position == 0 && route.steps.is_empty() {
            let start_idx = vehicle.start_index.unwrap_or(0);
            let to_job = matrix.duration(start_idx, job_loc)?;
            cost_delta = to_job as i64;
        } else if position < route.steps.len() {
            let prev_loc = if position == 0 {
                vehicle.start_index.unwrap_or(0)
            } else {
                route.steps[position - 1].location_index.unwrap_or(0)
            };
            let next_loc = route.steps[position].location_index.unwrap_or(0);

            let old_cost = matrix.duration(prev_loc, next_loc)? as i64;
            let new_cost = (matrix.duration(prev_loc, job_loc)? + matrix.duration(job_loc, next_loc)?) as i64;
            cost_delta = new_cost - old_cost;
        } else {
            let prev_loc = if route.steps.is_empty() {
                vehicle.start_index.unwrap_or(0)
            } else {
                route.steps[route.steps.len() - 1].location_index.unwrap_or(0)
            };
            cost_delta = matrix.duration(prev_loc, job_loc)? as i64;
        }

        Ok(cost_delta)
    }

    fn insert_job(
        job_idx: usize,
        route_idx: usize,
        position: usize,
        input: &Input,
        matrices: &std::collections::HashMap<String, MatrixSet>,
        solution: &mut Solution,
    ) -> Result<()> {
        let job = &input.jobs[job_idx];
        let vehicle = &input.vehicles[route_idx];
        let job_loc = job.location_index.unwrap();

        let matrix = matrices.get(&vehicle.profile).unwrap();

        let prev_loc = if position == 0 {
            vehicle.start_index.unwrap_or(0)
        } else {
            solution.routes[route_idx].steps[position - 1]
                .location_index
                .unwrap_or(0)
        };

        let duration = matrix.duration(prev_loc, job_loc)?;
        let distance = matrix.distance(prev_loc, job_loc)?;
        let arrival_time = if position == 0 {
            vehicle.time_window.map(|tw| tw.start()).unwrap_or(0) + duration
        } else {
            solution.routes[route_idx].steps[position - 1].service_end + duration
        };

        let mut current_load = if position == 0 {
            vec![0u32; vehicle.capacity.as_ref().map(|c| c.len()).unwrap_or(0)]
        } else {
            solution.routes[route_idx].steps[position - 1]
                .load_after
                .clone()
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

        solution.routes[route_idx].steps.insert(position, step);

        solution.routes[route_idx].duration += duration;
        solution.routes[route_idx].distance += distance;
        solution.routes[route_idx].service_time += job.service;

        Ok(())
    }
}

