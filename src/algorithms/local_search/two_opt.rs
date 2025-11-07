use crate::models::solution::Solution;
use crate::algorithms::delta_eval::DeltaEvaluator;
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;

pub struct TwoOpt;

impl TwoOpt {
    pub fn improve(solution: &mut Solution, matrices: &HashMap<String, MatrixSet>) -> Result<bool> {
        Self::improve_with_delta(solution, matrices)
    }

    pub fn improve_with_matrices(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        Self::improve_with_delta(solution, matrices)
    }

    pub fn improve_with_delta(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let mut improved = false;

        for route_idx in 0..solution.routes.len() {
            // TODO: Get actual vehicle profile from input instead of defaulting to "car"
            // For now, use first available matrix or fall back to "car"
            let profile = matrices.keys().next().map(|s| s.as_str()).unwrap_or("car");
            let matrix = matrices.get(profile).ok_or_else(|| {
                crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
            })?;

            let n = solution.routes[route_idx].steps.len();
            if n < 2 {
                continue;
            }

            for i in 0..n - 1 {
                for j in i + 1..n {
                    let route = &solution.routes[route_idx];
                    let delta = DeltaEvaluator::evaluate_two_opt(route, i, j, matrix)?;

                    if delta.is_improvement() {
                        let mut segment: Vec<_> = solution.routes[route_idx].steps.drain((i + 1)..=j).collect();
                        segment.reverse();
                        solution.routes[route_idx].steps.splice((i + 1)..(i + 1), segment);
                        solution.calculate_total_cost();
                        improved = true;
                    }
                }
            }
        }

        Ok(improved)
    }
}
