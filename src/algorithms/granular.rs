use crate::models::input::{Input, Job};
use crate::utils::distance::haversine_distance;
use crate::utils::matrix::MatrixSet;
use std::collections::HashMap;

pub struct GranularNeighborhood {
    candidates: HashMap<u64, Vec<u64>>,
    threshold: f64,
}

impl GranularNeighborhood {
    pub fn new(input: &Input, matrices: &HashMap<String, MatrixSet>, beta: f64) -> Self {
        let threshold = Self::compute_threshold(input, matrices, beta);
        let candidates = Self::build_candidate_lists(input, matrices, threshold);
        
        Self {
            candidates,
            threshold,
        }
    }

    fn compute_threshold(
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        beta: f64,
    ) -> f64 {
        let mut distances = Vec::new();

        for i in 0..input.jobs.len() {
            for j in (i + 1)..input.jobs.len() {
                let dist = Self::get_distance(&input.jobs[i], &input.jobs[j], matrices);
                distances.push(dist);
            }
        }

        if distances.is_empty() {
            return f64::MAX;
        }

        distances.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let avg = distances.iter().sum::<f64>() / distances.len() as f64;
        
        avg * beta
    }

    fn get_distance(
        job1: &Job,
        job2: &Job,
        matrices: &HashMap<String, MatrixSet>,
    ) -> f64 {
        if let (Some(coord1), Some(coord2)) = (&job1.location, &job2.location) {
            haversine_distance(*coord1, *coord2) as f64
        } else if let Some(matrix_set) = matrices.get("car") {
            if let (Some(idx1), Some(idx2)) = (job1.location_index, job2.location_index) {
                matrix_set.distance(idx1, idx2).unwrap_or(0) as f64
            } else {
                f64::MAX
            }
        } else {
            f64::MAX
        }
    }

    fn build_candidate_lists(
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
        threshold: f64,
    ) -> HashMap<u64, Vec<u64>> {
        let mut candidates = HashMap::new();

        for job in &input.jobs {
            let mut nearby = Vec::new();

            for other_job in &input.jobs {
                if job.id == other_job.id {
                    continue;
                }

                let dist = Self::get_distance(job, other_job, matrices);
                if dist <= threshold {
                    nearby.push(other_job.id);
                }
            }

            candidates.insert(job.id, nearby);
        }

        candidates
    }

    pub fn is_candidate(&self, job1_id: u64, job2_id: u64) -> bool {
        if let Some(candidates) = self.candidates.get(&job1_id) {
            candidates.contains(&job2_id)
        } else {
            false
        }
    }

    pub fn get_candidates(&self, job_id: u64) -> Option<&Vec<u64>> {
        self.candidates.get(&job_id)
    }

    pub fn threshold(&self) -> f64 {
        self.threshold
    }
}
