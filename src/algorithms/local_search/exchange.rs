use crate::models::solution::Solution;
use crate::models::input::{StepType, Input};
use crate::algorithms::delta_eval::DeltaEvaluator;
use crate::utils::depot::can_move_job_between_vehicles;
use crate::Result;

pub struct Exchange;

impl Exchange {
    pub fn improve(solution: &mut Solution) -> Result<bool> {
        let mut improved = false;

        improved |= Self::intra_route_exchange(solution)?;

        improved |= Self::inter_route_exchange(solution, None)?;

        if improved {
            solution.calculate_total_cost();
        }

        Ok(improved)
    }

    pub fn improve_with_input(solution: &mut Solution, input: &Input) -> Result<bool> {
        let mut improved = false;

        improved |= Self::intra_route_exchange(solution)?;

        improved |= Self::inter_route_exchange(solution, Some(input))?;

        if improved {
            solution.calculate_total_cost();
        }

        Ok(improved)
    }

    fn intra_route_exchange(solution: &mut Solution) -> Result<bool> {
        let original_cost = solution.cost;

        for route_idx in 0..solution.routes.len() {
            let route = &solution.routes[route_idx];
            if route.steps.len() < 2 {
                continue;
            }

            for i in 0..solution.routes[route_idx].steps.len() {
                if !matches!(solution.routes[route_idx].steps[i].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                    continue;
                }

                for j in (i + 1)..solution.routes[route_idx].steps.len() {
                    if !matches!(solution.routes[route_idx].steps[j].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                        continue;
                    }

                    solution.routes[route_idx].steps.swap(i, j);
                    solution.calculate_total_cost();
                    
                    if solution.cost < original_cost {
                        return Ok(true);
                    }
                    
                    solution.routes[route_idx].steps.swap(i, j);
                }
            }
        }

        Ok(false)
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

            if route.steps.len() < 2 {
                continue;
            }

            for i in 0..route.steps.len() {
                if !matches!(route.steps[i].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                    continue;
                }

                for j in (i + 1)..route.steps.len() {
                    if !matches!(route.steps[j].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                        continue;
                    }

                    let delta = DeltaEvaluator::evaluate_exchange_intra(route, i, j, matrix)?;
                    
                    if delta.is_improvement() {
                        solution.routes[route_idx].steps.swap(i, j);
                        solution.calculate_total_cost();
                        return Ok(true);
                    }
                }
            }
        }

        for route1_idx in 0..solution.routes.len() {
            for route2_idx in (route1_idx + 1)..solution.routes.len() {
                let route1 = &solution.routes[route1_idx];
                let route2 = &solution.routes[route2_idx];

                let profile = "car";
                let matrix = matrices.get(profile).ok_or_else(|| {
                    crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile))
                })?;

                for i in 0..route1.steps.len() {
                    if !matches!(route1.steps[i].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                        continue;
                    }

                    for j in 0..route2.steps.len() {
                        if !matches!(route2.steps[j].step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                            continue;
                        }

                        let delta = DeltaEvaluator::evaluate_exchange_inter(route1, i, route2, j, matrix, matrix)?;
                        
                        if delta.is_improvement() {
                            let step1 = solution.routes[route1_idx].steps[i].clone();
                            let step2 = solution.routes[route2_idx].steps[j].clone();

                            solution.routes[route1_idx].steps[i] = step2;
                            solution.routes[route2_idx].steps[j] = step1;
                            solution.calculate_total_cost();
                            return Ok(true);
                        }
                    }
                }
            }
        }

        Ok(solution.cost < original_cost)
    }


    fn inter_route_exchange(solution: &mut Solution, input: Option<&Input>) -> Result<bool> {
        let original_cost = solution.cost;
        let num_routes = solution.routes.len();

        if num_routes < 2 {
            return Ok(false);
        }

        for route1_idx in 0..num_routes {
            for route2_idx in (route1_idx + 1)..num_routes {
                let route1_len = solution.routes[route1_idx].steps.len();
                let route2_len = solution.routes[route2_idx].steps.len();

                for i in 0..route1_len {
                    if !matches!(
                        solution.routes[route1_idx].steps[i].step_type,
                        StepType::Job | StepType::Pickup | StepType::Delivery
                    ) {
                        continue;
                    }

                    for j in 0..route2_len {
                        if !matches!(
                            solution.routes[route2_idx].steps[j].step_type,
                            StepType::Job | StepType::Pickup | StepType::Delivery
                        ) {
                            continue;
                        }

                        if let (Some(input_data), Some(job1_id), Some(job2_id)) = (
                            input,
                            solution.routes[route1_idx].steps[i].job_id,
                            solution.routes[route2_idx].steps[j].job_id,
                        ) {
                            let vehicle1_id = solution.routes[route1_idx].vehicle_id;
                            let vehicle2_id = solution.routes[route2_idx].vehicle_id;

                            if !can_move_job_between_vehicles(job1_id, input_data, vehicle1_id, vehicle2_id) 
                                || !can_move_job_between_vehicles(job2_id, input_data, vehicle2_id, vehicle1_id) {
                                continue;
                            }
                        }

                        let step1 = solution.routes[route1_idx].steps[i].clone();
                        let step2 = solution.routes[route2_idx].steps[j].clone();

                        solution.routes[route1_idx].steps[i] = step2.clone();
                        solution.routes[route2_idx].steps[j] = step1.clone();
                        solution.calculate_total_cost();

                        if solution.cost < original_cost {
                            return Ok(true);
                        }

                        solution.routes[route1_idx].steps[i] = step1;
                        solution.routes[route2_idx].steps[j] = step2;
                    }
                }
            }
        }

        Ok(false)
    }

    pub fn improve_with_evaluation(
        solution: &mut Solution,
        input: &crate::models::input::Input,
        matrices: &std::collections::HashMap<String, crate::utils::matrix::MatrixSet>,
    ) -> Result<bool> {
        use crate::solver::constraints;
        let mut improved = false;

        for route1_idx in 0..solution.routes.len() {
            for route2_idx in (route1_idx + 1)..solution.routes.len() {
                let vehicle1 = input.vehicles.iter()
                    .find(|v| v.id == solution.routes[route1_idx].vehicle_id)
                    .ok_or_else(|| crate::Error::Internal("Vehicle 1 not found".to_string()))?;
                    
                let vehicle2 = input.vehicles.iter()
                    .find(|v| v.id == solution.routes[route2_idx].vehicle_id)
                    .ok_or_else(|| crate::Error::Internal("Vehicle 2 not found".to_string()))?;

                let profile1 = &vehicle1.profile;
                let profile2 = &vehicle2.profile;
                
                let matrix1 = matrices.get(profile1).ok_or_else(|| {
                    crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile1))
                })?;
                let matrix2 = matrices.get(profile2).ok_or_else(|| {
                    crate::Error::InvalidInput(format!("Matrix not found for profile: {}", profile2))
                })?;

                for step1_idx in 0..solution.routes[route1_idx].steps.len() {
                    let step1 = &solution.routes[route1_idx].steps[step1_idx];
                    
                    if !matches!(step1.step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                        continue;
                    }

                    for step2_idx in 0..solution.routes[route2_idx].steps.len() {
                        let step2 = &solution.routes[route2_idx].steps[step2_idx];
                        
                        if !matches!(step2.step_type, StepType::Job | StepType::Pickup | StepType::Delivery) {
                            continue;
                        }

                        let mut skills_ok = true;
                        
                        if let Some(job_id) = step1.job_id {
                            if let Some(job) = input.jobs.iter().find(|j| j.id == job_id) {
                                if !job.skills.is_empty() && !vehicle2.skills.is_empty() {
                                    if !constraints::check_skills(&vehicle2.skills, &job.skills) {
                                        skills_ok = false;
                                    }
                                }
                            }
                        }
                        
                        if let Some(job_id) = step2.job_id {
                            if let Some(job) = input.jobs.iter().find(|j| j.id == job_id) {
                                if !job.skills.is_empty() && !vehicle1.skills.is_empty() {
                                    if !constraints::check_skills(&vehicle1.skills, &job.skills) {
                                        skills_ok = false;
                                    }
                                }
                            }
                        }
                        
                        if !skills_ok {
                            continue;
                        }

                        let mut test_solution = solution.clone();
                        let temp = test_solution.routes[route1_idx].steps[step1_idx].clone();
                        test_solution.routes[route1_idx].steps[step1_idx] = 
                            test_solution.routes[route2_idx].steps[step2_idx].clone();
                        test_solution.routes[route2_idx].steps[step2_idx] = temp;

                        Self::recalculate_route_costs(&mut test_solution.routes[route1_idx], matrix1)?;
                        Self::recalculate_route_costs(&mut test_solution.routes[route2_idx], matrix2)?;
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

    fn recalculate_route_costs(
        route: &mut crate::models::solution::RouteState,
        matrix: &crate::utils::matrix::MatrixSet,
    ) -> Result<()> {
        for i in 1..route.steps.len() {
            let prev_loc = route.steps[i - 1].location_index.unwrap_or(0);
            let curr_loc = route.steps[i].location_index.unwrap_or(0);
            route.steps[i].duration_from_prev = matrix.duration(prev_loc, curr_loc)?;
            route.steps[i].distance_from_prev = matrix.distance(prev_loc, curr_loc)?;
        }
        Ok(())
    }

    pub fn improve_with_granular(
        solution: &mut Solution,
        granular: &crate::algorithms::granular::GranularNeighborhood,
    ) -> Result<bool> {
        let original_cost = solution.cost;

        for route1_idx in 0..solution.routes.len() {
            for route2_idx in (route1_idx + 1)..solution.routes.len() {
                let route1_len = solution.routes[route1_idx].steps.len();
                let route2_len = solution.routes[route2_idx].steps.len();

                for step1_idx in 0..route1_len {
                    if !matches!(
                        solution.routes[route1_idx].steps[step1_idx].step_type,
                        StepType::Job | StepType::Pickup | StepType::Delivery
                    ) {
                        continue;
                    }

                    let job1_id = match solution.routes[route1_idx].steps[step1_idx].job_id {
                        Some(id) => id,
                        None => continue,
                    };

                    for step2_idx in 0..route2_len {
                        if !matches!(
                            solution.routes[route2_idx].steps[step2_idx].step_type,
                            StepType::Job | StepType::Pickup | StepType::Delivery
                        ) {
                            continue;
                        }

                        let job2_id = match solution.routes[route2_idx].steps[step2_idx].job_id {
                            Some(id) => id,
                            None => continue,
                        };

                        if !granular.is_candidate(job1_id, job2_id) {
                            continue;
                        }

                        solution.routes[route1_idx].steps.swap(step1_idx, step1_idx);
                        solution.routes[route2_idx].steps.swap(step2_idx, step2_idx);
                        
                        let temp = solution.routes[route1_idx].steps[step1_idx].clone();
                        solution.routes[route1_idx].steps[step1_idx] = 
                            solution.routes[route2_idx].steps[step2_idx].clone();
                        solution.routes[route2_idx].steps[step2_idx] = temp;

                        solution.calculate_total_cost();

                        if solution.cost < original_cost {
                            return Ok(true);
                        }

                        let temp = solution.routes[route1_idx].steps[step1_idx].clone();
                        solution.routes[route1_idx].steps[step1_idx] = 
                            solution.routes[route2_idx].steps[step2_idx].clone();
                        solution.routes[route2_idx].steps[step2_idx] = temp;
                    }
                }
            }
        }

        solution.calculate_total_cost();
        Ok(solution.cost < original_cost)
    }
}

