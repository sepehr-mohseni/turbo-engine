use crate::models::solution::Solution;
use crate::models::input::{StepType, Job};
use crate::Result;
use rand::Rng;

fn create_dummy_job(job_id: u64) -> Job {
    Job {
        id: job_id,
        description: None,
        depot_id: None,
        location: None,
        location_index: None,
        setup: 0,
        service: 0,
        setup_per_type: None,
        service_per_type: None,
        amount: None,
        delivery: None,
        pickup: None,
        skills: vec![],
        priority: 0,
        time_windows: vec![],
    }
}

pub trait DestroyOperator: Send + Sync {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>>;
}

pub struct RandomRemoval;

impl DestroyOperator for RandomRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        let mut total_jobs: Vec<(usize, usize, u64)> = Vec::new();

        for (route_idx, route) in solution.routes.iter().enumerate() {
            for (step_idx, step) in route.steps.iter().enumerate() {
                if let Some(job_id) = step.job_id {
                    if matches!(step.step_type, StepType::Job) {
                        total_jobs.push((route_idx, step_idx, job_id));
                    }
                }
            }
        }

        let to_remove = num_to_remove.min(total_jobs.len());
        
        for _ in 0..to_remove {
            if total_jobs.is_empty() {
                break;
            }
            
            let idx = rng.gen_range(0..total_jobs.len());
            let (route_idx, step_idx, job_id) = total_jobs.remove(idx);
            
            if route_idx < solution.routes.len() && step_idx < solution.routes[route_idx].steps.len() {
                let _step = solution.routes[route_idx].steps.remove(step_idx);
                removed_jobs.push(create_dummy_job(job_id));

                for job in &mut total_jobs {
                    if job.0 == route_idx && job.1 > step_idx {
                        job.1 -= 1;
                    }
                }
            }
        }

        Ok(removed_jobs)
    }
}

pub struct WorstRemoval;

impl DestroyOperator for WorstRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        _rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        let mut job_costs: Vec<(usize, usize, u64, u64)> = Vec::new();

        for (route_idx, route) in solution.routes.iter().enumerate() {
            for (step_idx, step) in route.steps.iter().enumerate() {
                if let Some(job_id) = step.job_id {
                    if matches!(step.step_type, StepType::Job) {
                        let cost = step.distance_from_prev + step.duration_from_prev;
                        job_costs.push((route_idx, step_idx, job_id, cost));
                    }
                }
            }
        }

        job_costs.sort_by(|a, b| b.3.cmp(&a.3));

        let to_remove = num_to_remove.min(job_costs.len());
        
        for i in 0..to_remove {
            let (route_idx, mut step_idx, job_id, _) = job_costs[i];
            
            for j in 0..i {
                let (prev_route, prev_step, _, _) = job_costs[j];
                if prev_route == route_idx && prev_step < step_idx {
                    step_idx -= 1;
                }
            }
            
            if route_idx < solution.routes.len() && step_idx < solution.routes[route_idx].steps.len() {
                let _step = solution.routes[route_idx].steps.remove(step_idx);
                removed_jobs.push(create_dummy_job(job_id));
            }
        }

        Ok(removed_jobs)
    }
}

pub struct ShawRemoval {
    relatedness_weight: f64,
}

impl ShawRemoval {
    pub fn new(relatedness_weight: i32) -> Self {
        Self {
            relatedness_weight: relatedness_weight as f64,
        }
    }
}

impl DestroyOperator for ShawRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        let mut all_jobs: Vec<(usize, usize, u64, usize)> = Vec::new();

        for (route_idx, route) in solution.routes.iter().enumerate() {
            for (step_idx, step) in route.steps.iter().enumerate() {
                if let Some(job_id) = step.job_id {
                    if matches!(step.step_type, StepType::Job) {
                        let loc = step.location_index.unwrap_or(0);
                        all_jobs.push((route_idx, step_idx, job_id, loc));
                    }
                }
            }
        }

        if all_jobs.is_empty() {
            return Ok(removed_jobs);
        }

        let seed_idx = rng.gen_range(0..all_jobs.len());
        let mut to_remove_indices = vec![seed_idx];

        while to_remove_indices.len() < num_to_remove.min(all_jobs.len()) {
            let last_removed = all_jobs[*to_remove_indices.last().unwrap()];
            
            let mut similarities: Vec<(usize, f64)> = all_jobs.iter()
                .enumerate()
                .filter(|(idx, _)| !to_remove_indices.contains(idx))
                .map(|(idx, job)| {
                    let dist = ((job.3 as i32 - last_removed.3 as i32).abs()) as f64;
                    let similarity = 1.0 / (1.0 + dist / self.relatedness_weight);
                    (idx, similarity)
                })
                .collect();

            if similarities.is_empty() {
                break;
            }

            similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            to_remove_indices.push(similarities[0].0);
        }

        to_remove_indices.sort_by(|a, b| b.cmp(a));

        for idx in to_remove_indices {
            let (route_idx, step_idx, job_id, _) = all_jobs[idx];
            
            if route_idx < solution.routes.len() && step_idx < solution.routes[route_idx].steps.len() {
                let _step = solution.routes[route_idx].steps.remove(step_idx);
                removed_jobs.push(create_dummy_job(job_id));
            }
        }

        Ok(removed_jobs)
    }
}

pub struct RouteRemoval;

impl DestroyOperator for RouteRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        _num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        
        if solution.routes.is_empty() {
            return Ok(removed_jobs);
        }

        let route_idx = rng.gen_range(0..solution.routes.len());
        let route = &solution.routes[route_idx];

        for step in &route.steps {
            if let Some(job_id) = step.job_id {
                if matches!(step.step_type, StepType::Job) {
                    removed_jobs.push(create_dummy_job(job_id));
                }
            }
        }

        solution.routes.remove(route_idx);

        Ok(removed_jobs)
    }
}

pub struct ClusterRemoval {
    cluster_radius: f64,
}

impl ClusterRemoval {
    pub fn new(cluster_radius: f64) -> Self {
        Self { cluster_radius }
    }
}

impl DestroyOperator for ClusterRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        let mut all_jobs: Vec<(usize, usize, u64, usize)> = Vec::new();

        for (route_idx, route) in solution.routes.iter().enumerate() {
            for (step_idx, step) in route.steps.iter().enumerate() {
                if let Some(job_id) = step.job_id {
                    if matches!(step.step_type, StepType::Job) {
                        let loc = step.location_index.unwrap_or(0);
                        all_jobs.push((route_idx, step_idx, job_id, loc));
                    }
                }
            }
        }

        if all_jobs.is_empty() {
            return Ok(removed_jobs);
        }

        let seed_idx = rng.gen_range(0..all_jobs.len());
        let seed_job = all_jobs[seed_idx];
        let mut to_remove_indices = vec![seed_idx];

        for (idx, job) in all_jobs.iter().enumerate() {
            if to_remove_indices.len() >= num_to_remove {
                break;
            }
            if to_remove_indices.contains(&idx) {
                continue;
            }

            let dist = ((job.3 as i32 - seed_job.3 as i32).abs()) as f64;
            if dist <= self.cluster_radius {
                to_remove_indices.push(idx);
            }
        }

        to_remove_indices.sort_by(|a, b| b.cmp(a));

        for idx in to_remove_indices {
            let (route_idx, step_idx, job_id, _) = all_jobs[idx];
            
            if route_idx < solution.routes.len() && step_idx < solution.routes[route_idx].steps.len() {
                let _step = solution.routes[route_idx].steps.remove(step_idx);
                removed_jobs.push(create_dummy_job(job_id));
            }
        }

        Ok(removed_jobs)
    }
}

pub struct TimeOrientedRemoval {
    time_window: f64,
}

impl TimeOrientedRemoval {
    pub fn new(time_window: f64) -> Self {
        Self { time_window }
    }
}

impl DestroyOperator for TimeOrientedRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        let mut all_jobs: Vec<(usize, usize, u64, u64)> = Vec::new();

        for (route_idx, route) in solution.routes.iter().enumerate() {
            for (step_idx, step) in route.steps.iter().enumerate() {
                if let Some(job_id) = step.job_id {
                    if matches!(step.step_type, StepType::Job) {
                        let time = step.arrival_time;
                        all_jobs.push((route_idx, step_idx, job_id, time));
                    }
                }
            }
        }

        if all_jobs.is_empty() {
            return Ok(removed_jobs);
        }

        let seed_idx = rng.gen_range(0..all_jobs.len());
        let seed_time = all_jobs[seed_idx].3 as f64;
        let mut to_remove_indices = vec![seed_idx];

        for (idx, job) in all_jobs.iter().enumerate() {
            if to_remove_indices.len() >= num_to_remove {
                break;
            }
            if to_remove_indices.contains(&idx) {
                continue;
            }

            let time_diff = (job.3 as f64 - seed_time).abs();
            if time_diff <= self.time_window {
                to_remove_indices.push(idx);
            }
        }

        to_remove_indices.sort_by(|a, b| b.cmp(a));

        for idx in to_remove_indices {
            let (route_idx, step_idx, job_id, _) = all_jobs[idx];
            
            if route_idx < solution.routes.len() && step_idx < solution.routes[route_idx].steps.len() {
                let _step = solution.routes[route_idx].steps.remove(step_idx);
                removed_jobs.push(create_dummy_job(job_id));
            }
        }

        Ok(removed_jobs)
    }
}

pub struct NeighborhoodRemoval {
    num_neighbors: usize,
}

impl NeighborhoodRemoval {
    pub fn new(num_neighbors: usize) -> Self {
        Self { num_neighbors }
    }
}

impl DestroyOperator for NeighborhoodRemoval {
    fn destroy(
        &self,
        solution: &mut Solution,
        num_to_remove: usize,
        rng: &mut dyn rand::RngCore,
    ) -> Result<Vec<Job>> {
        let mut removed_jobs = Vec::new();
        let mut all_jobs: Vec<(usize, usize, u64, usize)> = Vec::new();

        for (route_idx, route) in solution.routes.iter().enumerate() {
            for (step_idx, step) in route.steps.iter().enumerate() {
                if let Some(job_id) = step.job_id {
                    if matches!(step.step_type, StepType::Job) {
                        let loc = step.location_index.unwrap_or(0);
                        all_jobs.push((route_idx, step_idx, job_id, loc));
                    }
                }
            }
        }

        if all_jobs.is_empty() {
            return Ok(removed_jobs);
        }

        let seed_idx = rng.gen_range(0..all_jobs.len());
        let seed_job = all_jobs[seed_idx];
        let mut to_remove_indices = vec![seed_idx];

        let mut neighbors: Vec<(usize, i32)> = all_jobs.iter()
            .enumerate()
            .filter(|(idx, _)| *idx != seed_idx)
            .map(|(idx, job)| {
                let dist = (job.3 as i32 - seed_job.3 as i32).abs();
                (idx, dist)
            })
            .collect();

        neighbors.sort_by_key(|(_, dist)| *dist);

        for (idx, _) in neighbors.iter().take(self.num_neighbors.min(num_to_remove - 1)) {
            to_remove_indices.push(*idx);
        }

        to_remove_indices.sort_by(|a, b| b.cmp(a));

        for idx in to_remove_indices {
            let (route_idx, step_idx, job_id, _) = all_jobs[idx];
            
            if route_idx < solution.routes.len() && step_idx < solution.routes[route_idx].steps.len() {
                let _step = solution.routes[route_idx].steps.remove(step_idx);
                removed_jobs.push(create_dummy_job(job_id));
            }
        }

        Ok(removed_jobs)
    }
}
