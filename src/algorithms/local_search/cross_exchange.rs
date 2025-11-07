use crate::models::solution::Solution;
use crate::models::input::{StepType, Input};
use crate::utils::depot::can_move_job_between_vehicles;
use crate::Result;

pub struct CrossExchange;

impl CrossExchange {
    pub fn improve(solution: &mut Solution) -> Result<bool> {
        Self::improve_internal(solution, None)
    }

    pub fn improve_with_input(solution: &mut Solution, input: &Input) -> Result<bool> {
        Self::improve_internal(solution, Some(input))
    }

    fn improve_internal(solution: &mut Solution, input: Option<&Input>) -> Result<bool> {
        let mut improved = false;

        for k1 in 1..=3 {
            for k2 in 1..=3 {
                improved |= Self::improve_with_k1_k2(solution, k1, k2, input)?;
                if improved {
                    solution.calculate_total_cost();
                    return Ok(true);
                }
            }
        }

        Ok(improved)
    }

    fn improve_with_k1_k2(solution: &mut Solution, k1: usize, k2: usize, input: Option<&Input>) -> Result<bool> {
        let original_cost = solution.cost;
        let num_routes = solution.routes.len();

        if num_routes < 2 {
            return Ok(false);
        }

        for route1_idx in 0..num_routes {
            for route2_idx in (route1_idx + 1)..num_routes {
                let route1_len = solution.routes[route1_idx].steps.len();
                let route2_len = solution.routes[route2_idx].steps.len();

                if route1_len < k1 || route2_len < k2 {
                    continue;
                }

                for i in 0..=route1_len.saturating_sub(k1) {
                    if !Self::is_valid_sequence(&solution.routes[route1_idx].steps, i, k1) {
                        continue;
                    }

                    for j in 0..=route2_len.saturating_sub(k2) {
                        if !Self::is_valid_sequence(&solution.routes[route2_idx].steps, j, k2) {
                            continue;
                        }

                        if let Some(input_data) = input {
                            let vehicle1_id = solution.routes[route1_idx].vehicle_id;
                            let vehicle2_id = solution.routes[route2_idx].vehicle_id;

                            let mut can_exchange = true;
                            for idx in i..i + k1 {
                                if let Some(job_id) = solution.routes[route1_idx].steps[idx].job_id {
                                    if !can_move_job_between_vehicles(job_id, input_data, vehicle1_id, vehicle2_id) {
                                        can_exchange = false;
                                        break;
                                    }
                                }
                            }

                            if can_exchange {
                                for idx in j..j + k2 {
                                    if let Some(job_id) = solution.routes[route2_idx].steps[idx].job_id {
                                        if !can_move_job_between_vehicles(job_id, input_data, vehicle2_id, vehicle1_id) {
                                            can_exchange = false;
                                            break;
                                        }
                                    }
                                }
                            }

                            if !can_exchange {
                                continue;
                            }
                        }

                        let route1_original = solution.routes[route1_idx].steps.clone();
                        let route2_original = solution.routes[route2_idx].steps.clone();

                        let seq1: Vec<_> = solution.routes[route1_idx].steps.drain(i..i + k1).collect();
                        let seq2: Vec<_> = solution.routes[route2_idx].steps.drain(j..j + k2).collect();

                        for (offset, step) in seq2.into_iter().enumerate() {
                            solution.routes[route1_idx].steps.insert(i + offset, step);
                        }

                        for (offset, step) in seq1.into_iter().enumerate() {
                            solution.routes[route2_idx].steps.insert(j + offset, step);
                        }

                        solution.calculate_total_cost();

                        if solution.cost < original_cost {
                            return Ok(true);
                        }

                        solution.routes[route1_idx].steps = route1_original;
                        solution.routes[route2_idx].steps = route2_original;
                    }
                }
            }
        }

        Ok(false)
    }

    fn is_valid_sequence(steps: &[crate::models::solution::RouteStep], start: usize, k: usize) -> bool {
        for i in 0..k {
            if start + i >= steps.len() {
                return false;
            }
            if !matches!(steps[start + i].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                return false;
            }
        }
        true
    }

    pub fn improve_first(solution: &mut Solution) -> Result<bool> {
        for k1 in 1..=3 {
            for k2 in 1..=3 {
                if Self::improve_with_k1_k2_first(solution, k1, k2)? {
                    solution.calculate_total_cost();
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn improve_with_k1_k2_first(solution: &mut Solution, k1: usize, k2: usize) -> Result<bool> {
        let original_cost = solution.cost;
        let num_routes = solution.routes.len();

        if num_routes < 2 {
            return Ok(false);
        }

        for route1_idx in 0..num_routes {
            for route2_idx in (route1_idx + 1)..num_routes {
                let route1_len = solution.routes[route1_idx].steps.len();
                let route2_len = solution.routes[route2_idx].steps.len();

                if route1_len < k1 || route2_len < k2 {
                    continue;
                }

                for i in 0..=route1_len.saturating_sub(k1) {
                    if !Self::is_valid_sequence(&solution.routes[route1_idx].steps, i, k1) {
                        continue;
                    }

                    for j in 0..=route2_len.saturating_sub(k2) {
                        if !Self::is_valid_sequence(&solution.routes[route2_idx].steps, j, k2) {
                            continue;
                        }

                        let route1_original = solution.routes[route1_idx].steps.clone();
                        let route2_original = solution.routes[route2_idx].steps.clone();

                        let seq1: Vec<_> = solution.routes[route1_idx].steps.drain(i..i + k1).collect();
                        let seq2: Vec<_> = solution.routes[route2_idx].steps.drain(j..j + k2).collect();

                        for (offset, step) in seq2.into_iter().enumerate() {
                            solution.routes[route1_idx].steps.insert(i + offset, step);
                        }

                        for (offset, step) in seq1.into_iter().enumerate() {
                            solution.routes[route2_idx].steps.insert(j + offset, step);
                        }

                        solution.calculate_total_cost();

                        if solution.cost < original_cost {
                            return Ok(true);
                        }

                        solution.routes[route1_idx].steps = route1_original;
                        solution.routes[route2_idx].steps = route2_original;
                    }
                }
            }
        }

        Ok(false)
    }
}
