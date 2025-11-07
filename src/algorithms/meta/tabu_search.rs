use crate::models::solution::Solution;
use crate::models::input::Input;
use crate::algorithms::local_search::{two_opt::TwoOpt, relocate::Relocate, exchange::Exchange};
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::{VecDeque, HashMap};

pub struct TabuSearchParams {
    pub tabu_tenure: usize,
    pub max_iterations: usize,
    pub aspiration_enabled: bool,
    pub strategic_oscillation: bool,
    pub oscillation_threshold: usize,
}

impl Default for TabuSearchParams {
    fn default() -> Self {
        Self {
            tabu_tenure: 7,
            max_iterations: 1000,
            aspiration_enabled: true,
            strategic_oscillation: true,
            oscillation_threshold: 50,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TabuMove {
    job_ids: Vec<u64>,
    route_ids: Vec<u64>,
    move_type: MoveType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MoveType {
    TwoOpt,
    Relocate,
    Exchange,
}

pub struct TabuSearch {
    params: TabuSearchParams,
    tabu_list: VecDeque<TabuMove>,
}

impl TabuSearch {
    pub fn new(params: TabuSearchParams) -> Self {
        Self {
            params,
            tabu_list: VecDeque::new(),
        }
    }

    pub fn optimize(&mut self, solution: &mut Solution, input: &Input, matrices: &HashMap<String, MatrixSet>) -> Result<()> {
        let mut best_solution = solution.clone();
        let mut best_cost = solution.cost;
        let mut iterations_without_improvement = 0;
        let mut oscillation_phase = false;
        let mut iterations_in_phase = 0;

        for _iteration in 0..self.params.max_iterations {
            let mut candidates = Vec::new();

            let mut neighbor = solution.clone();
            if TwoOpt::improve(&mut neighbor, matrices)? {
                candidates.push((neighbor.clone(), neighbor.cost, MoveType::TwoOpt));
            }

            neighbor = solution.clone();
            if Relocate::improve_with_input(&mut neighbor, input)? {
                candidates.push((neighbor.clone(), neighbor.cost, MoveType::Relocate));
            }

            neighbor = solution.clone();
            if Exchange::improve_with_input(&mut neighbor, input)? {
                candidates.push((neighbor.clone(), neighbor.cost, MoveType::Exchange));
            }

            if candidates.is_empty() {
                break;
            }

            if self.params.strategic_oscillation {
                if oscillation_phase {
                    candidates.sort_by_key(|(_, cost, _)| std::cmp::Reverse(*cost));
                } else {
                    candidates.sort_by_key(|(_, cost, _)| *cost);
                }
                
                iterations_in_phase += 1;
                if iterations_in_phase >= self.params.oscillation_threshold {
                    oscillation_phase = !oscillation_phase;
                    iterations_in_phase = 0;
                }
            } else {
                candidates.sort_by_key(|(_, cost, _)| *cost);
            }

            let mut selected = None;
            for (candidate_solution, candidate_cost, move_type) in candidates {
                let is_tabu = self.is_tabu(&candidate_solution, move_type);
                
                let aspiration = self.params.aspiration_enabled && candidate_cost < best_cost;

                if !is_tabu || aspiration {
                    selected = Some((candidate_solution, candidate_cost, move_type));
                    break;
                }
            }

            if let Some((new_solution, new_cost, move_type)) = selected {
                let move_info = self.extract_move_info(solution, &new_solution);
                
                *solution = new_solution.clone();

                self.add_to_tabu(move_info.0, move_info.1, move_type);

                if new_cost < best_cost {
                    best_solution = new_solution;
                    best_cost = new_cost;
                    iterations_without_improvement = 0;
                } else {
                    iterations_without_improvement += 1;
                }

                if iterations_without_improvement > self.params.max_iterations / 10 {
                    *solution = best_solution.clone();
                    iterations_without_improvement = 0;
                    self.tabu_list.clear();
                    
                    if self.params.strategic_oscillation {
                        oscillation_phase = !oscillation_phase;
                        iterations_in_phase = 0;
                    }
                }
            } else {
                break;
            }
        }

        *solution = best_solution;
        Ok(())
    }

    fn extract_move_info(&self, old_solution: &Solution, new_solution: &Solution) -> (Vec<u64>, Vec<u64>) {
        let mut affected_jobs = Vec::new();
        let mut affected_routes = Vec::new();

        for (route_idx, new_route) in new_solution.routes.iter().enumerate() {
            if let Some(old_route) = old_solution.routes.get(route_idx) {
                if new_route.steps.len() != old_route.steps.len() {
                    affected_routes.push(new_route.vehicle_id);
                    for step in &new_route.steps {
                        if let Some(job_id) = step.job_id {
                            affected_jobs.push(job_id);
                        }
                    }
                } else {
                    for (_step_idx, (new_step, old_step)) in new_route.steps.iter().zip(&old_route.steps).enumerate() {
                        if new_step.job_id != old_step.job_id {
                            affected_routes.push(new_route.vehicle_id);
                            if let Some(job_id) = new_step.job_id {
                                affected_jobs.push(job_id);
                            }
                            if let Some(job_id) = old_step.job_id {
                                affected_jobs.push(job_id);
                            }
                        }
                    }
                }
            }
        }

        if new_solution.routes.len() != old_solution.routes.len() {
            for route in &new_solution.routes[old_solution.routes.len()..] {
                affected_routes.push(route.vehicle_id);
                for step in &route.steps {
                    if let Some(job_id) = step.job_id {
                        affected_jobs.push(job_id);
                    }
                }
            }
        }

        affected_jobs.sort();
        affected_jobs.dedup();
        affected_routes.sort();
        affected_routes.dedup();

        (affected_jobs, affected_routes)
    }

    fn is_tabu(&self, solution: &Solution, _move_type: MoveType) -> bool {
        let mut current_jobs: Vec<u64> = Vec::new();
        let mut current_routes: Vec<u64> = Vec::new();

        for route in &solution.routes {
            current_routes.push(route.vehicle_id);
            for step in &route.steps {
                if let Some(job_id) = step.job_id {
                    current_jobs.push(job_id);
                }
            }
        }

        current_jobs.sort();
        current_routes.sort();

        for tabu_move in &self.tabu_list {
            let mut tabu_jobs = tabu_move.job_ids.clone();
            let mut tabu_routes = tabu_move.route_ids.clone();
            tabu_jobs.sort();
            tabu_routes.sort();

            let job_overlap = current_jobs.iter().filter(|j| tabu_jobs.contains(j)).count();
            let route_overlap = current_routes.iter().filter(|r| tabu_routes.contains(r)).count();

            if !tabu_jobs.is_empty() && job_overlap > tabu_jobs.len() / 2 {
                return true;
            }

            if !tabu_routes.is_empty() && route_overlap > 0 && route_overlap == tabu_routes.len() {
                return true;
            }
        }

        false
    }

    fn add_to_tabu(&mut self, job_ids: Vec<u64>, route_ids: Vec<u64>, move_type: MoveType) {
        let tabu_move = TabuMove {
            job_ids,
            route_ids,
            move_type,
        };

        self.tabu_list.push_back(tabu_move);

        if self.tabu_list.len() > self.params.tabu_tenure {
            self.tabu_list.pop_front();
        }
    }

    pub fn clear_tabu_list(&mut self) {
        self.tabu_list.clear();
    }
}

