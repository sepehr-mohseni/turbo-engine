use crate::models::solution::Solution;
use crate::models::input::Input;
use crate::algorithms::local_search::{two_opt::TwoOpt, relocate::Relocate, exchange::Exchange};
use crate::utils::matrix::MatrixSet;
use crate::Result;
use rand::Rng;
use std::collections::HashMap;

pub struct SimulatedAnnealingParams {
    pub initial_temp: f64,
    pub cooling_rate: f64,
    pub min_temp: f64,
    pub iterations_per_temp: usize,
    pub enable_adaptive: bool,
    pub enable_reheating: bool,
    pub reheat_threshold: usize,
    pub reheat_factor: f64,
}

impl Default for SimulatedAnnealingParams {
    fn default() -> Self {
        Self {
            initial_temp: 100.0,
            cooling_rate: 0.95,
            min_temp: 0.01,
            iterations_per_temp: 100,
            enable_adaptive: true,
            enable_reheating: true,
            reheat_threshold: 50,
            reheat_factor: 2.0,
        }
    }
}

pub struct SimulatedAnnealing {
    params: SimulatedAnnealingParams,
}

impl SimulatedAnnealing {
    pub fn new(params: SimulatedAnnealingParams) -> Self {
        Self { params }
    }

    pub fn optimize(&self, solution: &mut Solution, input: &Input, matrices: &HashMap<String, MatrixSet>) -> Result<()> {
        let mut current_cost = solution.cost;
        let mut best_solution = solution.clone();
        let mut best_cost = current_cost;
        
        let mut temperature = self.params.initial_temp;
        let mut rng = rand::thread_rng();
        let mut iterations_since_improvement = 0;
        let mut acceptance_count = 0;
        let mut total_attempts = 0;

        while temperature > self.params.min_temp {
            for _ in 0..self.params.iterations_per_temp {
                let operator = rng.gen_range(0..3);
                let mut neighbor = solution.clone();

                let _improved = match operator {
                    0 => TwoOpt::improve(&mut neighbor, matrices)?,
                    1 => Relocate::improve_with_input(&mut neighbor, input)?,
                    _ => Exchange::improve_with_input(&mut neighbor, input)?,
                };

                let neighbor_cost = neighbor.cost;
                let delta = neighbor_cost as i64 - current_cost as i64;

                total_attempts += 1;
                
                if delta < 0 || Self::accept_probability(delta as f64, temperature) > rng.r#gen::<f64>() {
                    *solution = neighbor;
                    current_cost = neighbor_cost;
                    acceptance_count += 1;

                    if current_cost < best_cost {
                        best_solution = solution.clone();
                        best_cost = current_cost;
                        iterations_since_improvement = 0;
                    } else {
                        iterations_since_improvement += 1;
                    }
                } else {
                    iterations_since_improvement += 1;
                }
            }

            if self.params.enable_adaptive {
                let acceptance_rate = acceptance_count as f64 / total_attempts.max(1) as f64;
                
                if acceptance_rate > 0.7 {
                    temperature *= 0.98;
                } else if acceptance_rate < 0.3 {
                    temperature *= 0.90;
                } else {
                    temperature *= self.params.cooling_rate;
                }
            } else {
                temperature *= self.params.cooling_rate;
            }

            if self.params.enable_reheating && iterations_since_improvement >= self.params.reheat_threshold {
                temperature = (temperature * self.params.reheat_factor).min(self.params.initial_temp);
                iterations_since_improvement = 0;
                acceptance_count = 0;
                total_attempts = 0;
            }
        }

        *solution = best_solution;
        Ok(())
    }

    fn accept_probability(delta: f64, temperature: f64) -> f64 {
        (-delta / temperature).exp()
    }
}
