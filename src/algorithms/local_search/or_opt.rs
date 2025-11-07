use crate::models::solution::Solution;
use crate::models::input::StepType;
use crate::Result;

pub struct OrOpt;

impl OrOpt {
    pub fn improve(solution: &mut Solution) -> Result<bool> {
        let mut improved = false;

        for k in 1..=3 {
            improved |= Self::improve_with_k(solution, k)?;
            if improved {
                break;
            }
        }

        if improved {
            solution.calculate_total_cost();
        }

        Ok(improved)
    }

    fn improve_with_k(solution: &mut Solution, k: usize) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let route_len = solution.routes[route_idx].steps.len();
            
            if route_len < k + 1 {
                continue;
            }

            for i in 0..=route_len.saturating_sub(k) {
                if !Self::is_valid_sequence(&solution.routes[route_idx].steps, i, k) {
                    continue;
                }

                for j in 0..route_len {
                    if j >= i && j < i + k {
                        continue;
                    }

                    let original_steps = solution.routes[route_idx].steps.clone();

                    let sequence: Vec<_> = original_steps[i..i + k].to_vec();

                    let mut new_steps = Vec::with_capacity(route_len);
                    
                    if j < i {
                        new_steps.extend_from_slice(&original_steps[0..j]);
                        new_steps.extend_from_slice(&sequence);
                        new_steps.extend_from_slice(&original_steps[j..i]);
                        new_steps.extend_from_slice(&original_steps[i + k..]);
                    } else {
                        new_steps.extend_from_slice(&original_steps[0..i]);
                        new_steps.extend_from_slice(&original_steps[i + k..j]);
                        new_steps.extend_from_slice(&sequence);
                        new_steps.extend_from_slice(&original_steps[j..]);
                    }

                    solution.routes[route_idx].steps = new_steps;
                    solution.calculate_total_cost();

                    if solution.cost < original_cost {
                        return Ok(true);
                    }

                    solution.routes[route_idx].steps = original_steps;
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
        for k in 1..=3 {
            if Self::improve_with_k_first(solution, k)? {
                solution.calculate_total_cost();
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn improve_with_k_first(solution: &mut Solution, k: usize) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let route_len = solution.routes[route_idx].steps.len();
            
            if route_len < k + 1 {
                continue;
            }

            for i in 0..=route_len.saturating_sub(k) {
                if !Self::is_valid_sequence(&solution.routes[route_idx].steps, i, k) {
                    continue;
                }

                for j in 0..route_len {
                    if j >= i && j < i + k {
                        continue;
                    }

                    let mut new_steps = solution.routes[route_idx].steps.clone();
                    let sequence: Vec<_> = new_steps.drain(i..i + k).collect();
                    let insert_pos = if j > i { j - k } else { j };
                    
                    for (offset, step) in sequence.into_iter().enumerate() {
                        new_steps.insert(insert_pos + offset, step);
                    }

                    let temp_steps = solution.routes[route_idx].steps.clone();
                    solution.routes[route_idx].steps = new_steps;
                    solution.calculate_total_cost();

                    if solution.cost < original_cost {
                        return Ok(true);
                    }

                    solution.routes[route_idx].steps = temp_steps;
                }
            }
        }

        Ok(false)
    }
}
