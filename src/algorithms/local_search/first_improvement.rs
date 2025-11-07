use crate::models::solution::Solution;
use crate::algorithms::delta_eval::DeltaEvaluator;
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;

pub struct FirstImprovement;

impl FirstImprovement {
    pub fn improve_with_relocate(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let route = &solution.routes[route_idx];
            let profile = "car";
            let matrix = matrices.get(profile).ok_or_else(|| {
                crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
            })?;

            for from_pos in 0..route.steps.len() {
                for to_pos in 0..=route.steps.len() {
                    if from_pos == to_pos || (from_pos as i32 - to_pos as i32).abs() == 1 {
                        continue;
                    }

                    let delta = DeltaEvaluator::evaluate_relocate(route, from_pos, to_pos, matrix)?;
                    
                    if delta.is_improvement() {
                        let step = solution.routes[route_idx].steps.remove(from_pos);
                        let insert_pos = if to_pos > from_pos { to_pos - 1 } else { to_pos };
                        solution.routes[route_idx].steps.insert(insert_pos, step);
                        solution.calculate_total_cost();
                        return Ok(true);
                    }
                }
            }
        }

        Ok(solution.cost < original_cost)
    }

    pub fn improve_with_exchange(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let route = &solution.routes[route_idx];
            let profile = "car";
            let matrix = matrices.get(profile).ok_or_else(|| {
                crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
            })?;

            if route.steps.len() < 2 {
                continue;
            }

            for i in 0..route.steps.len() {
                for j in (i + 1)..route.steps.len() {
                    let delta = DeltaEvaluator::evaluate_exchange_intra(route, i, j, matrix)?;
                    
                    if delta.is_improvement() {
                        solution.routes[route_idx].steps.swap(i, j);
                        solution.calculate_total_cost();
                        return Ok(true);
                    }
                }
            }
        }

        Ok(solution.cost < original_cost)
    }

    pub fn improve_with_two_opt(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let profile = "car";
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
                        return Ok(true);
                    }
                }
            }
        }

        Ok(solution.cost < original_cost)
    }

    pub fn improve(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
        max_iterations: usize,
    ) -> Result<bool> {
        let mut improved = false;
        let mut iteration = 0;

        while iteration < max_iterations {
            let mut local_improved = false;

            local_improved |= Self::improve_with_relocate(solution, matrices)?;
            if local_improved {
                improved = true;
                iteration += 1;
                continue;
            }

            local_improved |= Self::improve_with_exchange(solution, matrices)?;
            if local_improved {
                improved = true;
                iteration += 1;
                continue;
            }

            local_improved |= Self::improve_with_two_opt(solution, matrices)?;
            if local_improved {
                improved = true;
                iteration += 1;
                continue;
            }

            if !local_improved {
                break;
            }
        }

        Ok(improved)
    }
}
