use crate::models::input::{Input, StepType};
use crate::models::solution::{Solution, RouteState, RouteStep};
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;

pub struct SolomonI1Constructor {
    mu: f64,
    lambda: f64,
    alpha1: f64,
    alpha2: f64,
}

impl SolomonI1Constructor {
    pub fn new() -> Self {
        Self {
            mu: 1.0,
            lambda: 1.0,
            alpha1: 1.0,
            alpha2: 0.0,
        }
    }

    pub fn with_params(mu: f64, lambda: f64, alpha1: f64, alpha2: f64) -> Self {
        Self {
            mu,
            lambda,
            alpha1,
            alpha2,
        }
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

        // Use first vehicle's profile, defaulting to "car" if no vehicles
        let profile = if !input.vehicles.is_empty() {
            &input.vehicles[0].profile
        } else {
            "car"
        };
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        let depot_loc = if !input.vehicles.is_empty() && input.vehicles[0].start_index.is_some() {
            input.vehicles[0].start_index.unwrap()
        } else {
            0
        };

        let mut unrouted: Vec<usize> = (0..input.jobs.len()).collect();
        let mut routes = Vec::new();

        while !unrouted.is_empty() {
            let seed_idx = self.select_seed(&unrouted, input, matrix, depot_loc)?;
            unrouted.retain(|&idx| idx != seed_idx);

            let mut route = RouteState::new((routes.len() + 1) as u64);
            let seed_job = &input.jobs[seed_idx];
            
            route.steps.push(RouteStep {
                step_type: StepType::Job,
                job_id: Some(seed_job.id),
                location_index: seed_job.location_index.or(Some(0)),
                arrival_time: 0,
                service_start: 0,
                service_end: 0,
                setup_time: 0,
                service_time: seed_job.service,
                waiting_time: 0,
                load_before: vec![0],
                load_after: vec![seed_job.delivery.as_ref().and_then(|d| d.first().copied()).unwrap_or(0)],
                distance_from_prev: 0,
                duration_from_prev: 0,
            });

            while !unrouted.is_empty() {
                let (best_job_idx, best_position, best_c1) = self.find_best_insertion(
                    &route,
                    &unrouted,
                    input,
                    matrix,
                    depot_loc,
                )?;

                if best_c1 == f64::MAX {
                    break;
                }

                unrouted.retain(|&idx| idx != best_job_idx);
                let job = &input.jobs[best_job_idx];
                
                route.steps.insert(best_position, RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: job.service,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
            }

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

            routes.push(route);
        }

        let mut solution = Solution {
            routes,
            unassigned: Vec::new(),
            cost: 0,
        };
        solution.calculate_total_cost();
        Ok(solution)
    }

    fn select_seed(
        &self,
        unrouted: &[usize],
        input: &Input,
        matrix: &MatrixSet,
        depot_loc: usize,
    ) -> Result<usize> {
        let mut best_idx = unrouted[0];
        let mut best_criterion = f64::MIN;

        for &job_idx in unrouted {
            let job = &input.jobs[job_idx];
            let job_loc = job.location_index.unwrap_or(0);
            let dist = matrix.distance(depot_loc, job_loc)? as f64;
            
            let tw_start = if !job.time_windows.is_empty() {
                job.time_windows[0].0 as f64
            } else {
                0.0
            };

            let criterion = self.alpha1 * dist + self.alpha2 * tw_start;

            if criterion > best_criterion {
                best_criterion = criterion;
                best_idx = job_idx;
            }
        }

        Ok(best_idx)
    }

    fn find_best_insertion(
        &self,
        route: &RouteState,
        unrouted: &[usize],
        input: &Input,
        matrix: &MatrixSet,
        depot_loc: usize,
    ) -> Result<(usize, usize, f64)> {
        let mut best_job = unrouted[0];
        let mut best_position = 0;
        let mut best_c1 = f64::MAX;

        for &job_idx in unrouted {
            let job = &input.jobs[job_idx];
            let job_loc = job.location_index.unwrap_or(0);

            for pos in 0..=route.steps.len() {
                let prev_loc = if pos == 0 {
                    depot_loc
                } else {
                    route.steps[pos - 1].location_index.unwrap_or(0)
                };

                let next_loc = if pos < route.steps.len() {
                    route.steps[pos].location_index.unwrap_or(0)
                } else {
                    depot_loc
                };

                let c11 = matrix.distance(prev_loc, job_loc)? as f64
                    + matrix.distance(job_loc, next_loc)? as f64
                    - self.mu * matrix.distance(prev_loc, next_loc)? as f64;

                let d0j = matrix.distance(depot_loc, job_loc)? as f64;
                let c12 = self.lambda * d0j;

                let c1 = self.alpha1 * c11 + self.alpha2 * c12;

                if c1 < best_c1 {
                    best_c1 = c1;
                    best_job = job_idx;
                    best_position = pos;
                }
            }
        }

        Ok((best_job, best_position, best_c1))
    }
}
