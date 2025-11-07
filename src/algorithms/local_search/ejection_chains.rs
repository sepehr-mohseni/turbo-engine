use crate::models::solution::Solution;
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;

pub struct EjectionChains;

impl EjectionChains {
    pub fn improve(
        solution: &mut Solution,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let original_cost = solution.cost;
        
        let mut improved = Self::one_one_chains(solution, matrices)?;
        improved |= Self::two_two_chains(solution, matrices)?;
        improved |= Self::three_three_chains(solution, matrices)?;

        Ok(improved || solution.cost < original_cost)
    }

    fn one_one_chains(
        solution: &mut Solution,
        _matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let n_routes = solution.routes.len();
        if n_routes < 2 {
            return Ok(false);
        }

        for route_i in 0..n_routes {
            for route_j in 0..n_routes {
                if route_i == route_j {
                    continue;
                }

                let route_i_len = solution.routes[route_i].steps.len();
                let route_j_len = solution.routes[route_j].steps.len();

                if route_i_len == 0 {
                    continue;
                }

                for pos_i in 0..route_i_len {
                    for pos_j in 0..=route_j_len {
                        let cost_before = solution.cost;
                        
                        let step_i = solution.routes[route_i].steps.remove(pos_i);
                        solution.routes[route_j].steps.insert(pos_j, step_i);
                        
                        solution.calculate_total_cost();

                        if solution.cost < cost_before {
                            return Ok(true);
                        }

                        let step_back = solution.routes[route_j].steps.remove(pos_j);
                        solution.routes[route_i].steps.insert(pos_i, step_back);
                        solution.cost = cost_before;
                    }
                }
            }
        }

        Ok(false)
    }

    fn two_two_chains(
        solution: &mut Solution,
        _matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let n_routes = solution.routes.len();
        if n_routes < 2 {
            return Ok(false);
        }

        for route_i in 0..n_routes {
            for route_j in 0..n_routes {
                if route_i == route_j {
                    continue;
                }

                let route_i_len = solution.routes[route_i].steps.len();
                let route_j_len = solution.routes[route_j].steps.len();

                if route_i_len < 2 || route_j_len < 2 {
                    continue;
                }

                for pos_i in 0..route_i_len - 1 {
                    for pos_j in 0..route_j_len - 1 {
                        let cost_before = solution.cost;

                        let mut chain_i: Vec<_> = solution.routes[route_i].steps.drain(pos_i..pos_i + 2).collect();
                        let mut chain_j: Vec<_> = solution.routes[route_j].steps.drain(pos_j..pos_j + 2).collect();

                        solution.routes[route_i].steps.splice(pos_i..pos_i, chain_j.drain(..));
                        solution.routes[route_j].steps.splice(pos_j..pos_j, chain_i.drain(..));

                        solution.calculate_total_cost();

                        if solution.cost < cost_before {
                            return Ok(true);
                        }

                        let mut chain_i_back: Vec<_> = solution.routes[route_i].steps.drain(pos_i..pos_i + 2).collect();
                        let mut chain_j_back: Vec<_> = solution.routes[route_j].steps.drain(pos_j..pos_j + 2).collect();
                        
                        solution.routes[route_i].steps.splice(pos_i..pos_i, chain_i_back.drain(..));
                        solution.routes[route_j].steps.splice(pos_j..pos_j, chain_j_back.drain(..));
                        solution.cost = cost_before;
                    }
                }
            }
        }

        Ok(false)
    }

    fn three_three_chains(
        solution: &mut Solution,
        _matrices: &HashMap<String, MatrixSet>,
    ) -> Result<bool> {
        let n_routes = solution.routes.len();
        if n_routes < 2 {
            return Ok(false);
        }

        for route_i in 0..n_routes {
            for route_j in 0..n_routes {
                if route_i == route_j {
                    continue;
                }

                let route_i_len = solution.routes[route_i].steps.len();
                let route_j_len = solution.routes[route_j].steps.len();

                if route_i_len < 3 || route_j_len < 3 {
                    continue;
                }

                for pos_i in 0..route_i_len - 2 {
                    for pos_j in 0..route_j_len - 2 {
                        let cost_before = solution.cost;

                        let mut chain_i: Vec<_> = solution.routes[route_i].steps.drain(pos_i..pos_i + 3).collect();
                        let mut chain_j: Vec<_> = solution.routes[route_j].steps.drain(pos_j..pos_j + 3).collect();

                        solution.routes[route_i].steps.splice(pos_i..pos_i, chain_j.drain(..));
                        solution.routes[route_j].steps.splice(pos_j..pos_j, chain_i.drain(..));

                        solution.calculate_total_cost();

                        if solution.cost < cost_before {
                            return Ok(true);
                        }

                        let mut chain_i_back: Vec<_> = solution.routes[route_i].steps.drain(pos_i..pos_i + 3).collect();
                        let mut chain_j_back: Vec<_> = solution.routes[route_j].steps.drain(pos_j..pos_j + 3).collect();
                        
                        solution.routes[route_i].steps.splice(pos_i..pos_i, chain_i_back.drain(..));
                        solution.routes[route_j].steps.splice(pos_j..pos_j, chain_j_back.drain(..));
                        solution.cost = cost_before;
                    }
                }
            }
        }

        Ok(false)
    }
}
