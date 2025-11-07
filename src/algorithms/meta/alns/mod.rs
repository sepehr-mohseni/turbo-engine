pub mod destroy;
pub mod repair;
pub mod weights;

use crate::models::solution::Solution;
use crate::models::input::Input;
use crate::utils::matrix::MatrixSet;
use crate::algorithms::move_cache::MoveCache;
use crate::Result;
use rand::Rng;
use std::collections::HashMap;

use destroy::{DestroyOperator, RandomRemoval, WorstRemoval, ShawRemoval, RouteRemoval};
use repair::{RepairOperator, GreedyInsertion, RegretInsertion, NoiseInsertion, ClusterInsertion, TimeWindowInsertion};
use weights::AdaptiveWeights;

pub struct ALNS {
    destroy_operators: Vec<Box<dyn DestroyOperator>>,
    repair_operators: Vec<Box<dyn RepairOperator>>,
    weights: AdaptiveWeights,
    max_iterations: usize,
    destroy_percentage: f64,
    move_cache: MoveCache,
    use_cache: bool,
}

impl ALNS {
    pub fn new(max_iterations: usize) -> Self {
        let destroy_ops: Vec<Box<dyn DestroyOperator>> = vec![
            Box::new(RandomRemoval),
            Box::new(WorstRemoval),
            Box::new(ShawRemoval::new(3)),
            Box::new(RouteRemoval),
        ];

        let repair_ops: Vec<Box<dyn RepairOperator>> = vec![
            Box::new(GreedyInsertion),
            Box::new(RegretInsertion::new(2)),
            Box::new(RegretInsertion::new(3)),
            Box::new(NoiseInsertion::new(0.1)),
            Box::new(ClusterInsertion::new(10.0)),
            Box::new(TimeWindowInsertion),
        ];

        let num_destroy = destroy_ops.len();
        let num_repair = repair_ops.len();

        Self {
            destroy_operators: destroy_ops,
            repair_operators: repair_ops,
            weights: AdaptiveWeights::new(num_destroy, num_repair),
            max_iterations,
            destroy_percentage: 0.3,
            move_cache: MoveCache::new(200),
            use_cache: true,
        }
    }

    pub fn with_cache_size(mut self, size: usize) -> Self {
        self.move_cache = MoveCache::new(size);
        self
    }

    pub fn disable_cache(mut self) -> Self {
        self.use_cache = false;
        self
    }

    pub fn optimize(
        &mut self,
        initial_solution: &Solution,
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<Solution> {
        let mut best_solution = initial_solution.clone();
        let mut current_solution = initial_solution.clone();
        let mut rng = rand::thread_rng();

        let mut temperature = Self::initial_temperature(&current_solution);
        let cooling_rate = 0.99;

        for iteration in 0..self.max_iterations {
            let destroy_idx = self.weights.select_destroy_operator(&mut rng);
            let repair_idx = self.weights.select_repair_operator(&mut rng);

            let mut new_solution = current_solution.clone();
            
            let num_to_remove = ((self.count_jobs(&new_solution) as f64 * self.destroy_percentage) as usize).max(1);
            
            let removed_jobs = self.destroy_operators[destroy_idx].destroy(
                &mut new_solution,
                num_to_remove,
                &mut rng,
            )?;

            self.repair_operators[repair_idx].repair(
                &mut new_solution,
                &removed_jobs,
                input,
                matrices,
                &mut rng,
            )?;

            new_solution.calculate_total_cost();

            let delta = new_solution.cost as i64 - current_solution.cost as i64;
            let accept = if delta < 0 {
                true
            } else {
                let prob = (-(delta as f64) / temperature).exp();
                rng.gen_range(0.0..1.0) < prob
            };

            if accept {
                if new_solution.cost < best_solution.cost {
                    self.weights.update_operators(destroy_idx, repair_idx, 3);
                    best_solution = new_solution.clone();
                } else if new_solution.cost < current_solution.cost {
                    self.weights.update_operators(destroy_idx, repair_idx, 2);
                } else {
                    self.weights.update_operators(destroy_idx, repair_idx, 1);
                }

                current_solution = new_solution;
            } else {
                self.weights.update_operators(destroy_idx, repair_idx, 0);
            }

            temperature *= cooling_rate;

            if iteration % 100 == 0 {
                self.weights.normalize();
                if self.use_cache && iteration % 500 == 0 {
                    self.move_cache.rebuild(&current_solution);
                }
            }
        }

        Ok(best_solution)
    }

    fn initial_temperature(solution: &Solution) -> f64 {
        solution.cost as f64 * 0.1
    }

    fn count_jobs(&self, solution: &Solution) -> usize {
        solution.routes.iter()
            .map(|r| r.steps.iter()
                .filter(|s| matches!(s.step_type, crate::models::input::StepType::Job))
                .count())
            .sum()
    }
}

