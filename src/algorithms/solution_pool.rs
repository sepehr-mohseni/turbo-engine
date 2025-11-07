use crate::models::solution::Solution;
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct SolutionPool {
    solutions: Vec<Solution>,
    max_size: usize,
    elite_size: usize,
}

impl SolutionPool {
    pub fn new(max_size: usize, elite_size: usize) -> Self {
        Self {
            solutions: Vec::with_capacity(max_size),
            max_size,
            elite_size,
        }
    }

    pub fn add(&mut self, solution: Solution) -> bool {
        if self.contains_similar(&solution, 0.95) {
            return false;
        }

        if self.solutions.len() < self.max_size {
            self.solutions.push(solution);
            self.solutions.sort_by_key(|s| s.cost);
            return true;
        }

        if solution.cost < self.solutions.last().unwrap().cost {
            self.solutions.pop();
            self.solutions.push(solution);
            self.solutions.sort_by_key(|s| s.cost);
            return true;
        }

        false
    }

    pub fn get_best(&self) -> Option<&Solution> {
        self.solutions.first()
    }

    pub fn get_elite(&self) -> &[Solution] {
        let end = self.elite_size.min(self.solutions.len());
        &self.solutions[..end]
    }

    pub fn get_all(&self) -> &[Solution] {
        &self.solutions
    }

    pub fn get_diverse_pair(&self) -> Option<(&Solution, &Solution)> {
        if self.solutions.len() < 2 {
            return None;
        }

        let mut max_distance = 0;
        let mut best_pair = (0, 1);

        for i in 0..self.solutions.len() {
            for j in (i + 1)..self.solutions.len() {
                let dist = self.hamming_distance(&self.solutions[i], &self.solutions[j]);
                if dist > max_distance {
                    max_distance = dist;
                    best_pair = (i, j);
                }
            }
        }

        Some((&self.solutions[best_pair.0], &self.solutions[best_pair.1]))
    }

    fn contains_similar(&self, solution: &Solution, threshold: f64) -> bool {
        for existing in &self.solutions {
            let similarity = self.compute_similarity(existing, solution);
            if similarity >= threshold {
                return true;
            }
        }
        false
    }

    fn compute_similarity(&self, sol1: &Solution, sol2: &Solution) -> f64 {
        let mut common_edges = 0;
        let mut total_edges = 0;

        for route1 in &sol1.routes {
            for i in 0..route1.steps.len().saturating_sub(1) {
                let job1 = route1.steps[i].job_id;
                let job2 = route1.steps[i + 1].job_id;
                
                if let (Some(j1), Some(j2)) = (job1, job2) {
                    total_edges += 1;
                    
                    for route2 in &sol2.routes {
                        for j in 0..route2.steps.len().saturating_sub(1) {
                            if let (Some(r2j1), Some(r2j2)) = (route2.steps[j].job_id, route2.steps[j + 1].job_id) {
                                if (r2j1 == j1 && r2j2 == j2) || (r2j1 == j2 && r2j2 == j1) {
                                    common_edges += 1;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        if total_edges == 0 {
            0.0
        } else {
            common_edges as f64 / total_edges as f64
        }
    }

    fn hamming_distance(&self, sol1: &Solution, sol2: &Solution) -> usize {
        let mut distance = 0;

        let jobs1: BTreeSet<u64> = sol1.routes.iter()
            .flat_map(|r| r.steps.iter())
            .filter_map(|s| s.job_id)
            .collect();

        for &job in &jobs1 {
            let route1 = sol1.routes.iter().position(|r| {
                r.steps.iter().any(|s| s.job_id == Some(job))
            });

            let route2 = sol2.routes.iter().position(|r| {
                r.steps.iter().any(|s| s.job_id == Some(job))
            });

            if route1 != route2 {
                distance += 1;
            }
        }

        distance
    }

    pub fn clear(&mut self) {
        self.solutions.clear();
    }

    pub fn len(&self) -> usize {
        self.solutions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.solutions.is_empty()
    }
}
