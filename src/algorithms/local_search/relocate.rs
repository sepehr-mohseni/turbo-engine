use crate::models::solution::Solution;
use crate::models::input::{StepType, Input};
use crate::algorithms::delta_eval::DeltaEvaluator;
use crate::utils::depot::can_move_job_between_vehicles;
use crate::Result;
pub struct Relocate;

impl Relocate {
    pub fn improve(solution: &mut Solution) -> Result<bool> {
        let mut improved = false;

        improved |= Self::intra_route_relocate(solution)?;

        improved |= Self::inter_route_relocate(solution, None)?;

        if improved {
            solution.calculate_total_cost();
        }

        Ok(improved)
    }

    pub fn improve_with_input(solution: &mut Solution, input: &Input) -> Result<bool> {
        let mut improved = false;

        improved |= Self::intra_route_relocate(solution)?;

        improved |= Self::inter_route_relocate(solution, Some(input))?;

        if improved {
            solution.calculate_total_cost();
        }

        Ok(improved)
    }

    fn intra_route_relocate(solution: &mut Solution) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            if solution.routes[route_idx].steps.len() < 2 {
                continue;
            }

            for i in 0..solution.routes[route_idx].steps.len() {
                if !matches!(solution.routes[route_idx].steps[i].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                    continue;
                }

                for j in 0..solution.routes[route_idx].steps.len() {
                    if i == j || (i as i32 - j as i32).abs() == 1 {
                        continue;
                    }

                    let step = solution.routes[route_idx].steps.remove(i);
                    let insert_pos = if j > i { j - 1 } else { j };
                    solution.routes[route_idx].steps.insert(insert_pos, step);
                    solution.calculate_total_cost();

                    if solution.cost < original_cost {
                        return Ok(true);
                    }

                    let step = solution.routes[route_idx].steps.remove(insert_pos);
                    solution.routes[route_idx].steps.insert(i, step);
                }
            }
        }

        Ok(false)
    }

    fn inter_route_relocate(solution: &mut Solution, input: Option<&Input>) -> Result<bool> {
        let original_cost = solution.cost;
        let num_routes = solution.routes.len();

        if num_routes < 2 {
            return Ok(false);
        }

        for from_route_idx in 0..num_routes {
            for to_route_idx in 0..num_routes {
                if from_route_idx == to_route_idx {
                    continue;
                }

                let from_steps_count = solution.routes[from_route_idx].steps.len();
                
                for step_idx in 0..from_steps_count {
                    let step = &solution.routes[from_route_idx].steps[step_idx];
                    
                    if !matches!(step.step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                        continue;
                    }

                    if let (Some(input_data), Some(job_id)) = (input, step.job_id) {
                        let from_vehicle_id = solution.routes[from_route_idx].vehicle_id;
                        let to_vehicle_id = solution.routes[to_route_idx].vehicle_id;
                        
                        if !can_move_job_between_vehicles(job_id, input_data, from_vehicle_id, to_vehicle_id) {
                            continue;
                        }
                    }

                    let step = solution.routes[from_route_idx].steps.remove(step_idx);
                    solution.routes[to_route_idx].steps.push(step.clone());
                    solution.calculate_total_cost();
                    
                    if solution.cost < original_cost {
                        return Ok(true);
                    }

                    solution.routes[to_route_idx].steps.pop();
                    solution.routes[from_route_idx].steps.insert(step_idx, step);
                }
            }
        }

        Ok(false)
    }

    pub fn improve_with_constraints(
        solution: &mut Solution,
        input: &crate::models::input::Input,
    ) -> Result<bool> {
        use crate::solver::constraints;
        let mut improved = false;

        for route_idx in 0..solution.routes.len() {
            let route = &solution.routes[route_idx];
            let _vehicle = input.vehicles.iter()
                .find(|v| v.id == route.vehicle_id)
                .ok_or_else(|| crate::Error::Internal("Vehicle not found".to_string()))?;

            for step_idx in 0..route.steps.len() {
                let step = &route.steps[step_idx];
                
                if !matches!(step.step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                    continue;
                }

                for target_route_idx in 0..solution.routes.len() {
                    let target_vehicle = input.vehicles.iter()
                        .find(|v| v.id == solution.routes[target_route_idx].vehicle_id)
                        .ok_or_else(|| crate::Error::Internal("Target vehicle not found".to_string()))?;

                    if let Some(job_id) = step.job_id {
                        if let Some(job) = input.jobs.iter().find(|j| j.id == job_id) {
                            if !job.skills.is_empty() && !target_vehicle.skills.is_empty() {
                                if !constraints::check_skills(&target_vehicle.skills, &job.skills) {
                                    continue;
                                }
                            }
                        }
                    }

                    for target_pos in 0..=solution.routes[target_route_idx].steps.len() {
                        if route_idx == target_route_idx && target_pos == step_idx {
                            continue;
                        }

                        let mut test_solution = solution.clone();
                        let removed_step = test_solution.routes[route_idx].steps.remove(step_idx);
                        
                        let actual_pos = if route_idx == target_route_idx && target_pos > step_idx {
                            target_pos - 1
                        } else {
                            target_pos
                        };
                        
                        test_solution.routes[target_route_idx].steps.insert(actual_pos, removed_step);

                        let target_route = &test_solution.routes[target_route_idx];
                        if let Some(capacity) = &target_vehicle.capacity {
                            let mut current_load = vec![0u32; capacity.len()];
                            let mut capacity_ok = true;
                            
                            for step in &target_route.steps {
                                if let Some(job_id) = step.job_id {
                                    if let Some(job) = input.jobs.iter().find(|j| j.id == job_id) {
                                        if let Some(delivery) = &job.delivery {
                                            if !constraints::check_capacity(&current_load, delivery, capacity) {
                                                capacity_ok = false;
                                                break;
                                            }
                                            for (i, &del) in delivery.iter().enumerate() {
                                                current_load[i] += del;
                                            }
                                        }
                                    }
                                }
                            }
                            
                            if !capacity_ok {
                                continue;
                            }
                        }

                        test_solution.calculate_total_cost();
                        
                        if test_solution.cost < solution.cost {
                            *solution = test_solution;
                            improved = true;
                            return Ok(improved);
                        }
                    }
                }
            }
        }

        Ok(improved)
    }

    pub fn improve_with_delta(
        solution: &mut Solution,
        matrices: &std::collections::HashMap<String, crate::utils::matrix::MatrixSet>,
    ) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let route = &solution.routes[route_idx];
            
            let profile = "car";
            let matrix = matrices.get(profile).ok_or_else(|| {
                crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
            })?;

            for from_pos in 0..route.steps.len() {
                if !matches!(route.steps[from_pos].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                    continue;
                }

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

        for from_route_idx in 0..solution.routes.len() {
            let from_profile = "car";
            let from_matrix = matrices.get(from_profile).ok_or_else(|| {
                crate::Error::InvalidInput(format!("Matrix not found for profile: {}", from_profile))
            })?;

            for to_route_idx in 0..solution.routes.len() {
                if from_route_idx == to_route_idx {
                    continue;
                }

                let to_profile = "car";
                let to_matrix = matrices.get(to_profile).ok_or_else(|| {
                    crate::Error::InvalidInput(format!("Matrix not found for profile: {}", to_profile))
                })?;

                let from_steps_count = solution.routes[from_route_idx].steps.len();

                for step_idx in 0..from_steps_count {
                    let step = &solution.routes[from_route_idx].steps[step_idx];
                    
                    if !matches!(step.step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                        continue;
                    }

                    for to_pos in 0..=solution.routes[to_route_idx].steps.len() {
                        let mut delta_cost = 0i64;

                        if step_idx > 0 && step_idx < solution.routes[from_route_idx].steps.len() - 1 {
                            let loc_before = solution.routes[from_route_idx].steps[step_idx - 1].location_index.unwrap_or(0);
                            let loc_current = solution.routes[from_route_idx].steps[step_idx].location_index.unwrap_or(0);
                            let loc_after = solution.routes[from_route_idx].steps[step_idx + 1].location_index.unwrap_or(0);

                            delta_cost -= from_matrix.distance(loc_before, loc_current)? as i64;
                            delta_cost -= from_matrix.distance(loc_current, loc_after)? as i64;
                            delta_cost += from_matrix.distance(loc_before, loc_after)? as i64;
                        }

                        if to_pos > 0 && to_pos < solution.routes[to_route_idx].steps.len() {
                            let loc_before = solution.routes[to_route_idx].steps[to_pos - 1].location_index.unwrap_or(0);
                            let loc_after = solution.routes[to_route_idx].steps[to_pos].location_index.unwrap_or(0);
                            let loc_insert = solution.routes[from_route_idx].steps[step_idx].location_index.unwrap_or(0);

                            delta_cost -= to_matrix.distance(loc_before, loc_after)? as i64;
                            delta_cost += to_matrix.distance(loc_before, loc_insert)? as i64;
                            delta_cost += to_matrix.distance(loc_insert, loc_after)? as i64;
                        }

                        if delta_cost < 0 {
                            let step = solution.routes[from_route_idx].steps.remove(step_idx);
                            solution.routes[to_route_idx].steps.insert(to_pos, step);
                            solution.calculate_total_cost();
                            return Ok(true);
                        }
                    }
                }
            }
        }

        Ok(solution.cost < original_cost)
    }

    pub fn improve_with_granular(
        solution: &mut Solution,
        granular: &crate::algorithms::granular::GranularNeighborhood,
    ) -> Result<bool> {
        let original_cost = solution.cost;
        let num_routes = solution.routes.len();

        for from_route_idx in 0..num_routes {
            let from_route_len = solution.routes[from_route_idx].steps.len();
            if from_route_len < 2 {
                continue;
            }

            for step_idx in 0..from_route_len {
                if !matches!(
                    solution.routes[from_route_idx].steps[step_idx].step_type,
                    StepType::Job | StepType::Pickup | StepType::Delivery
                ) {
                    continue;
                }

                let job_id = match solution.routes[from_route_idx].steps[step_idx].job_id {
                    Some(id) => id,
                    None => continue,
                };

                for to_route_idx in 0..num_routes {
                    if from_route_idx == to_route_idx {
                        continue;
                    }

                    let to_route_len = solution.routes[to_route_idx].steps.len();

                    for to_pos in 0..=to_route_len {
                        let target_job_id = if to_pos > 0 {
                            solution.routes[to_route_idx].steps[to_pos - 1].job_id
                        } else if to_pos < to_route_len {
                            solution.routes[to_route_idx].steps[to_pos].job_id
                        } else {
                            None
                        };

                        if let Some(target_id) = target_job_id {
                            if !granular.is_candidate(job_id, target_id) {
                                continue;
                            }
                        }

                        let step = solution.routes[from_route_idx].steps.remove(step_idx);
                        solution.routes[to_route_idx].steps.insert(to_pos, step);
                        solution.calculate_total_cost();

                        if solution.cost < original_cost {
                            return Ok(true);
                        }

                        let step = solution.routes[to_route_idx].steps.remove(to_pos);
                        solution.routes[from_route_idx].steps.insert(step_idx, step);
                        solution.calculate_total_cost();
                    }
                }
            }
        }

        Ok(false)
    }
}
