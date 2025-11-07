use crate::models::solution::Solution;
use crate::models::input::{Job, Input, StepType};
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;

pub trait RepairOperator: Send + Sync {
    fn repair(
        &self,
        solution: &mut Solution,
        removed_jobs: &[Job],
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        rng: &mut dyn rand::RngCore,
    ) -> Result<()>;
}

pub struct GreedyInsertion;

impl RepairOperator for GreedyInsertion {
    fn repair(
        &self,
        solution: &mut Solution,
        removed_jobs: &[Job],
        _input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        _rng: &mut dyn rand::RngCore,
    ) -> Result<()> {
        let profile = "car";
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        for job in removed_jobs {
            let mut best_route_idx = 0;
            let mut best_position = 0;
            let mut best_cost_increase = u64::MAX;

            for (route_idx, route) in solution.routes.iter().enumerate() {
                for pos in 0..=route.steps.len() {
                    let cost_increase = self.calculate_insertion_cost(
                        route,
                        pos,
                        job,
                        matrix,
                    )?;

                    if cost_increase < best_cost_increase {
                        best_cost_increase = cost_increase;
                        best_route_idx = route_idx;
                        best_position = pos;
                    }
                }
            }

            if solution.routes.is_empty() {
                let mut new_route = crate::models::solution::RouteState::new(1);
                new_route.steps.push(crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
                solution.routes.push(new_route);
            } else {
                solution.routes[best_route_idx].steps.insert(best_position, crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
            }
        }

        Ok(())
    }
}

impl GreedyInsertion {
    fn calculate_insertion_cost(
        &self,
        route: &crate::models::solution::RouteState,
        position: usize,
        job: &Job,
        matrix: &MatrixSet,
    ) -> Result<u64> {
        if route.steps.is_empty() {
            return Ok(0);
        }

        let job_loc = job.location_index.unwrap_or(0);

        let before_loc = if position > 0 {
            route.steps[position - 1].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let after_loc = if position < route.steps.len() {
            route.steps[position].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let old_cost = if position > 0 && position < route.steps.len() {
            matrix.distance(before_loc, after_loc)?
        } else {
            0
        };

        let new_cost = matrix.distance(before_loc, job_loc)? + matrix.distance(job_loc, after_loc)?;

        Ok(new_cost.saturating_sub(old_cost))
    }
}

pub struct RegretInsertion {
    k: usize,
}

impl RegretInsertion {
    pub fn new(k: usize) -> Self {
        Self { k }
    }
}

impl RepairOperator for RegretInsertion {
    fn repair(
        &self,
        solution: &mut Solution,
        removed_jobs: &[Job],
        _input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        _rng: &mut dyn rand::RngCore,
    ) -> Result<()> {
        let profile = "car";
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        let mut jobs_to_insert: Vec<Job> = removed_jobs.to_vec();

        while !jobs_to_insert.is_empty() {
            let mut best_job_idx = 0;
            let mut best_regret = 0i64;
            let mut best_route_idx = 0;
            let mut best_position = 0;

            for (job_idx, job) in jobs_to_insert.iter().enumerate() {
                let mut costs: Vec<(usize, usize, u64)> = Vec::new();

                for (route_idx, route) in solution.routes.iter().enumerate() {
                    for pos in 0..=route.steps.len() {
                        let cost = self.calculate_insertion_cost(route, pos, job, matrix)?;
                        costs.push((route_idx, pos, cost));
                    }
                }

                if costs.is_empty() {
                    costs.push((0, 0, 0));
                }

                costs.sort_by_key(|c| c.2);

                let regret = if costs.len() >= self.k {
                    (1..self.k).map(|i| costs[i].2 as i64 - costs[0].2 as i64).sum()
                } else {
                    costs.iter().skip(1).map(|c| c.2 as i64).sum::<i64>()
                        - (costs[0].2 as i64) * (costs.len().saturating_sub(1) as i64)
                };

                if regret > best_regret {
                    best_regret = regret;
                    best_job_idx = job_idx;
                    best_route_idx = costs[0].0;
                    best_position = costs[0].1;
                }
            }

            let job = jobs_to_insert.remove(best_job_idx);

            if solution.routes.is_empty() {
                let mut new_route = crate::models::solution::RouteState::new(1);
                new_route.steps.push(crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
                solution.routes.push(new_route);
            } else if best_route_idx < solution.routes.len() {
                solution.routes[best_route_idx].steps.insert(best_position, crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
            }
        }

        Ok(())
    }
}

impl RegretInsertion {
    fn calculate_insertion_cost(
        &self,
        route: &crate::models::solution::RouteState,
        position: usize,
        job: &Job,
        matrix: &MatrixSet,
    ) -> Result<u64> {
        if route.steps.is_empty() {
            return Ok(0);
        }

        let job_loc = job.location_index.unwrap_or(0);

        let before_loc = if position > 0 {
            route.steps[position - 1].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let after_loc = if position < route.steps.len() {
            route.steps[position].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let old_cost = if position > 0 && position < route.steps.len() {
            matrix.distance(before_loc, after_loc)?
        } else {
            0
        };

        let new_cost = matrix.distance(before_loc, job_loc)? + matrix.distance(job_loc, after_loc)?;

        Ok(new_cost.saturating_sub(old_cost))
    }
}

pub struct NoiseInsertion {
    noise_factor: f64,
}

impl NoiseInsertion {
    pub fn new(noise_factor: f64) -> Self {
        Self { noise_factor }
    }
}

impl RepairOperator for NoiseInsertion {
    fn repair(
        &self,
        solution: &mut Solution,
        removed_jobs: &[Job],
        _input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        rng: &mut dyn rand::RngCore,
    ) -> Result<()> {
        use rand::Rng;
        
        let profile = "car";
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        for job in removed_jobs {
            let mut best_route_idx = 0;
            let mut best_position = 0;
            let mut best_cost_with_noise = f64::MAX;

            for (route_idx, route) in solution.routes.iter().enumerate() {
                for pos in 0..=route.steps.len() {
                    let cost = self.calculate_insertion_cost(route, pos, job, matrix)? as f64;
                    
                    let noise = 1.0 + (rng.r#gen::<f64>() - 0.5) * 2.0 * self.noise_factor;
                    let cost_with_noise = cost * noise;

                    if cost_with_noise < best_cost_with_noise {
                        best_cost_with_noise = cost_with_noise;
                        best_route_idx = route_idx;
                        best_position = pos;
                    }
                }
            }

            if solution.routes.is_empty() {
                let mut new_route = crate::models::solution::RouteState::new(1);
                new_route.steps.push(crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
                solution.routes.push(new_route);
            } else {
                solution.routes[best_route_idx].steps.insert(best_position, crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
            }
        }

        Ok(())
    }
}

impl NoiseInsertion {
    fn calculate_insertion_cost(
        &self,
        route: &crate::models::solution::RouteState,
        position: usize,
        job: &Job,
        matrix: &MatrixSet,
    ) -> Result<u64> {
        if route.steps.is_empty() {
            return Ok(0);
        }

        let job_loc = job.location_index.unwrap_or(0);

        let before_loc = if position > 0 {
            route.steps[position - 1].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let after_loc = if position < route.steps.len() {
            route.steps[position].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let old_cost = if position > 0 && position < route.steps.len() {
            matrix.distance(before_loc, after_loc)?
        } else {
            0
        };

        let new_cost = matrix.distance(before_loc, job_loc)? + matrix.distance(job_loc, after_loc)?;

        Ok(new_cost.saturating_sub(old_cost))
    }
}

pub struct ClusterInsertion {
    cluster_radius: f64,
}

impl ClusterInsertion {
    pub fn new(cluster_radius: f64) -> Self {
        Self { cluster_radius }
    }
}

impl RepairOperator for ClusterInsertion {
    fn repair(
        &self,
        solution: &mut Solution,
        removed_jobs: &[Job],
        _input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        _rng: &mut dyn rand::RngCore,
    ) -> Result<()> {
        let profile = "car";
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        let mut clusters: Vec<Vec<Job>> = Vec::new();
        let mut unassigned_jobs: Vec<Job> = removed_jobs.to_vec();

        while !unassigned_jobs.is_empty() {
            let seed = unassigned_jobs.remove(0);
            let seed_loc = seed.location_index.unwrap_or(0);
            let mut cluster = vec![seed];

            unassigned_jobs.retain(|job| {
                let job_loc = job.location_index.unwrap_or(0);
                let dist = ((job_loc as i32 - seed_loc as i32).abs()) as f64;
                if dist <= self.cluster_radius {
                    cluster.push(job.clone());
                    false
                } else {
                    true
                }
            });

            clusters.push(cluster);
        }

        for cluster in clusters {
            for job in cluster {
                let mut best_route_idx = 0;
                let mut best_position = 0;
                let mut best_cost_increase = u64::MAX;

                for (route_idx, route) in solution.routes.iter().enumerate() {
                    for pos in 0..=route.steps.len() {
                        let cost_increase = self.calculate_insertion_cost(route, pos, &job, matrix)?;

                        if cost_increase < best_cost_increase {
                            best_cost_increase = cost_increase;
                            best_route_idx = route_idx;
                            best_position = pos;
                        }
                    }
                }

                if solution.routes.is_empty() {
                    let mut new_route = crate::models::solution::RouteState::new(1);
                    new_route.steps.push(crate::models::solution::RouteStep {
                        step_type: StepType::Job,
                        job_id: Some(job.id),
                        location_index: job.location_index.or(Some(0)),
                        arrival_time: 0,
                        service_start: 0,
                        service_end: 0,
                        setup_time: 0,
                        service_time: 0,
                        waiting_time: 0,
                        load_before: vec![0],
                        load_after: vec![0],
                        distance_from_prev: 0,
                        duration_from_prev: 0,
                    });
                    solution.routes.push(new_route);
                } else {
                    solution.routes[best_route_idx].steps.insert(best_position, crate::models::solution::RouteStep {
                        step_type: StepType::Job,
                        job_id: Some(job.id),
                        location_index: job.location_index.or(Some(0)),
                        arrival_time: 0,
                        service_start: 0,
                        service_end: 0,
                        setup_time: 0,
                        service_time: 0,
                        waiting_time: 0,
                        load_before: vec![0],
                        load_after: vec![0],
                        distance_from_prev: 0,
                        duration_from_prev: 0,
                    });
                }
            }
        }

        Ok(())
    }
}

impl ClusterInsertion {
    fn calculate_insertion_cost(
        &self,
        route: &crate::models::solution::RouteState,
        position: usize,
        job: &Job,
        matrix: &MatrixSet,
    ) -> Result<u64> {
        if route.steps.is_empty() {
            return Ok(0);
        }

        let job_loc = job.location_index.unwrap_or(0);

        let before_loc = if position > 0 {
            route.steps[position - 1].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let after_loc = if position < route.steps.len() {
            route.steps[position].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let old_cost = if position > 0 && position < route.steps.len() {
            matrix.distance(before_loc, after_loc)?
        } else {
            0
        };

        let new_cost = matrix.distance(before_loc, job_loc)? + matrix.distance(job_loc, after_loc)?;

        Ok(new_cost.saturating_sub(old_cost))
    }
}

pub struct TimeWindowInsertion;

impl RepairOperator for TimeWindowInsertion {
    fn repair(
        &self,
        solution: &mut Solution,
        removed_jobs: &[Job],
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        _rng: &mut dyn rand::RngCore,
    ) -> Result<()> {
        let profile = "car";
        let matrix = matrices.get(profile).ok_or_else(|| {
            crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
        })?;

        let mut jobs_with_urgency: Vec<(Job, u64)> = removed_jobs
            .iter()
            .map(|job| {
                let job_from_input = input.jobs.iter().find(|j| j.id == job.id);
                let urgency = if let Some(j) = job_from_input {
                    if !j.time_windows.is_empty() {
                        j.time_windows[0].1
                    } else {
                        u64::MAX
                    }
                } else {
                    u64::MAX
                };
                (job.clone(), urgency)
            })
            .collect();

        jobs_with_urgency.sort_by_key(|(_, urgency)| *urgency);

        for (job, _) in jobs_with_urgency {
            let mut best_route_idx = 0;
            let mut best_position = 0;
            let mut best_cost_increase = u64::MAX;

            for (route_idx, route) in solution.routes.iter().enumerate() {
                for pos in 0..=route.steps.len() {
                    let cost_increase = self.calculate_insertion_cost(route, pos, &job, matrix)?;

                    if cost_increase < best_cost_increase {
                        best_cost_increase = cost_increase;
                        best_route_idx = route_idx;
                        best_position = pos;
                    }
                }
            }

            if solution.routes.is_empty() {
                let mut new_route = crate::models::solution::RouteState::new(1);
                new_route.steps.push(crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
                solution.routes.push(new_route);
            } else {
                solution.routes[best_route_idx].steps.insert(best_position, crate::models::solution::RouteStep {
                    step_type: StepType::Job,
                    job_id: Some(job.id),
                    location_index: job.location_index.or(Some(0)),
                    arrival_time: 0,
                    service_start: 0,
                    service_end: 0,
                    setup_time: 0,
                    service_time: 0,
                    waiting_time: 0,
                    load_before: vec![0],
                    load_after: vec![0],
                    distance_from_prev: 0,
                    duration_from_prev: 0,
                });
            }
        }

        Ok(())
    }
}

impl TimeWindowInsertion {
    fn calculate_insertion_cost(
        &self,
        route: &crate::models::solution::RouteState,
        position: usize,
        job: &Job,
        matrix: &MatrixSet,
    ) -> Result<u64> {
        if route.steps.is_empty() {
            return Ok(0);
        }

        let job_loc = job.location_index.unwrap_or(0);

        let before_loc = if position > 0 {
            route.steps[position - 1].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let after_loc = if position < route.steps.len() {
            route.steps[position].location_index.unwrap_or(0)
        } else {
            job_loc
        };

        let old_cost = if position > 0 && position < route.steps.len() {
            matrix.distance(before_loc, after_loc)?
        } else {
            0
        };

        let new_cost = matrix.distance(before_loc, job_loc)? + matrix.distance(job_loc, after_loc)?;

        Ok(new_cost.saturating_sub(old_cost))
    }
}
