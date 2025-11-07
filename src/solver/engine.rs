use crate::algorithms::construction::parallel::ParallelConstruction;
use crate::algorithms::construction::{
    InsertionConstructor, NearestNeighborConstructor, SavingsConstructor, SolomonI1Constructor,
    SweepConstructor,
};
use crate::models::{input::Input, output::Output, solution::Solution};
use crate::utils::matrix::{Matrix, MatrixSet};
use crate::Result;
use std::collections::HashMap;

/// Main solver for Vehicle Routing Problems (VRP).
///
/// The solver provides multiple algorithms for solving VRP instances:
/// - Construction heuristics (nearest neighbor, insertion, savings, sweep, Solomon I1)
/// - Local search operators (2-opt, relocate, exchange, or-opt, cross-exchange)
/// - Metaheuristics (ALNS, HGS, Simulated Annealing, Tabu Search)
/// - Adaptive algorithm selection based on problem size
///
/// # Examples
///
/// ```no_run
/// use turbo_engine::{Solver, io};
/// use std::io::stdin;
///
/// let input = io::parse_input(stdin()).unwrap();
/// let solver = Solver::new(input).unwrap();
/// let output = solver.solve_adaptive().unwrap();
/// ```
pub struct Solver {
    input: Input,
    matrices: HashMap<String, MatrixSet>,
}

impl Solver {
    /// Creates a new solver instance from validated input.
    ///
    /// This will validate the input and build distance/duration matrices if not provided.
    /// If no matrices are provided, it will compute them using haversine distance
    /// from coordinates (with a warning).
    ///
    /// # Arguments
    ///
    /// * `input` - The VRP problem instance
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Input validation fails (duplicate IDs, invalid constraints, etc.)
    /// - Matrices are malformed or missing required data
    /// - No coordinates or matrices are available for distance calculations
    pub fn new(input: Input) -> Result<Self> {
        input.validate()?;

        let matrices = Self::build_matrices(&input)?;

        Ok(Self { input, matrices })
    }

    fn build_matrices(input: &Input) -> Result<HashMap<String, MatrixSet>> {
        let mut matrices = HashMap::new();

        if let Some(ref input_matrices) = input.matrices {
            for (profile, matrix_data) in input_matrices {
                let durations = Matrix::new(matrix_data.durations.clone())?;
                let distances = if let Some(ref d) = matrix_data.distances {
                    Some(Matrix::new(d.clone())?)
                } else {
                    None
                };
                let costs = if let Some(ref c) = matrix_data.costs {
                    Some(Matrix::new(c.clone())?)
                } else {
                    None
                };

                let matrix_set = MatrixSet::new(durations, distances, costs)?;
                matrices.insert(profile.clone(), matrix_set);
            }
        } else {
            eprintln!(
                "Warning: No matrices provided. Using coordinate-based distance calculation."
            );
            eprintln!("For production use, provide pre-computed matrices for better accuracy.");

            let mut locations = Vec::new();

            for job in &input.jobs {
                if let Some(coords) = &job.location {
                    locations.push(*coords);
                } else if let Some(idx) = job.location_index {
                    while locations.len() <= idx {
                        locations.push(crate::models::input::Coordinates::new(0.0, 0.0));
                    }
                }
            }

            for vehicle in &input.vehicles {
                if let Some(coords) = &vehicle.start {
                    locations.push(*coords);
                }
                if let Some(coords) = &vehicle.end {
                    locations.push(*coords);
                }
            }

            if locations.is_empty() {
                return Err(crate::Error::InvalidInput(
                    "No matrices provided and no coordinates found in input".to_string(),
                ));
            }

            let n = locations.len();
            let mut duration_matrix = vec![vec![0u64; n]; n];
            let mut distance_matrix = vec![vec![0u64; n]; n];

            for i in 0..n {
                for j in 0..n {
                    if i != j {
                        let dist =
                            crate::utils::distance::haversine_distance(locations[i], locations[j]);
                        distance_matrix[i][j] = dist;
                        duration_matrix[i][j] = ((dist as f64 / 50000.0) * 3600.0) as u64;
                    }
                }
            }

            let durations = Matrix::new(duration_matrix)?;
            let distances = Matrix::new(distance_matrix)?;
            let matrix_set = MatrixSet::new(durations, Some(distances), None)?;

            matrices.insert("car".to_string(), matrix_set);
        }

        Ok(matrices)
    }

    /// Solves the VRP using parallel construction heuristics.
    ///
    /// Runs 5 construction algorithms in parallel and returns the best solution:
    /// - Nearest Neighbor
    /// - Best Insertion (Cheapest)
    /// - Best Insertion (Regret)  
    /// - Clarke-Wright Savings
    /// - Sweep Algorithm
    /// - Solomon I1
    ///
    /// This is fast but may not find the optimal solution. For better quality,
    /// use `solve_adaptive()` or specific metaheuristics.
    ///
    /// # Returns
    ///
    /// The best solution found among the parallel constructions.
    pub fn solve(&self) -> Result<Output> {
        let solution = ParallelConstruction::build_best(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_nearest_neighbor(&self) -> Result<Output> {
        let solution = NearestNeighborConstructor::construct(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_best_insertion_cheapest(&self) -> Result<Output> {
        use crate::algorithms::construction::insertion::InsertionType;
        let solution = InsertionConstructor::construct_with_type(
            &self.input,
            &self.matrices,
            InsertionType::Cheapest,
        )?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_best_insertion_regret(&self) -> Result<Output> {
        use crate::algorithms::construction::insertion::InsertionType;
        let solution = InsertionConstructor::construct_with_type(
            &self.input,
            &self.matrices,
            InsertionType::Regret,
        )?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_savings(&self) -> Result<Output> {
        let solution = SavingsConstructor::construct(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_sweep(&self) -> Result<Output> {
        let solution = SweepConstructor::new().build(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_solomon_i1(&self) -> Result<Output> {
        let solution = SolomonI1Constructor::new().build(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        self.solution_to_output(solution)
    }

    pub fn solve_with_optimization(&self) -> Result<Output> {
        use crate::algorithms::meta::alns::ALNS;

        let best_initial = ParallelConstruction::build_best(&self.input, &self.matrices)?;

        if best_initial.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        let mut alns = ALNS::new(1000);
        let solution = alns.optimize(&best_initial, &self.input, &self.matrices)?;

        self.solution_to_output(solution)
    }

    pub fn solve_with_local_search(&self) -> Result<Output> {
        use crate::algorithms::granular::GranularNeighborhood;
        use crate::algorithms::local_search::{
            cross_exchange::CrossExchange, ejection_chains::EjectionChains, exchange::Exchange,
            or_opt::OrOpt, relocate::Relocate, two_opt::TwoOpt,
        };
        use crate::config::{
            GRANULAR_SEARCH_MIN_JOBS, GRANULAR_THRESHOLD_BETA, LOCAL_SEARCH_MAX_ROUNDS,
        };

        let mut solution = ParallelConstruction::build_best(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        let use_granular = self.input.jobs.len() > GRANULAR_SEARCH_MIN_JOBS;
        let granular = if use_granular {
            Some(GranularNeighborhood::new(
                &self.input,
                &self.matrices,
                GRANULAR_THRESHOLD_BETA,
            ))
        } else {
            None
        };

        for _ in 0..LOCAL_SEARCH_MAX_ROUNDS {
            let mut improved = false;

            improved |= TwoOpt::improve(&mut solution, &self.matrices)?;
            improved |= OrOpt::improve(&mut solution)?;

            if let Some(ref granular_search) = granular {
                improved |= Relocate::improve_with_granular(&mut solution, granular_search)?;
                improved |= Exchange::improve_with_granular(&mut solution, granular_search)?;
            } else {
                improved |= Relocate::improve_with_input(&mut solution, &self.input)?;
                improved |= Exchange::improve_with_input(&mut solution, &self.input)?;
            }

            improved |= CrossExchange::improve_with_input(&mut solution, &self.input)?;
            improved |= EjectionChains::improve(&mut solution, &self.matrices)?;

            if !improved {
                break;
            }
        }

        self.solution_to_output(solution)
    }

    pub fn solve_with_hgs(&self) -> Result<Output> {
        use crate::algorithms::meta::hgs::HGS;

        let initial_solutions = ParallelConstruction::build_all(&self.input, &self.matrices)?;

        if initial_solutions.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        let mut hgs = HGS::new(100, 20, 1000, &self.matrices);
        let solution = hgs.optimize(&self.input, initial_solutions)?;

        self.solution_to_output(solution)
    }

    pub fn solve_with_simulated_annealing(&self) -> Result<Output> {
        use crate::algorithms::meta::simulated_annealing::{
            SimulatedAnnealing, SimulatedAnnealingParams,
        };

        let mut solution = ParallelConstruction::build_best(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        let params = SimulatedAnnealingParams::default();
        let sa = SimulatedAnnealing::new(params);
        sa.optimize(&mut solution, &self.input, &self.matrices)?;

        self.solution_to_output(solution)
    }

    pub fn solve_with_tabu_search(&self) -> Result<Output> {
        use crate::algorithms::meta::tabu_search::{TabuSearch, TabuSearchParams};

        let mut solution = ParallelConstruction::build_best(&self.input, &self.matrices)?;

        if solution.routes.is_empty() && !self.input.jobs.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        let params = TabuSearchParams::default();
        let mut tabu = TabuSearch::new(params);
        tabu.optimize(&mut solution, &self.input, &self.matrices)?;

        self.solution_to_output(solution)
    }

    /// Adaptively selects the best algorithm based on problem characteristics.
    ///
    /// **Recommended for most use cases.**
    ///
    /// The selection strategy:
    /// - **Small problems (<50 jobs)**: ALNS with 500 iterations
    /// - **Medium problems (50-200 jobs)**: HGS with moderate population
    /// - **Large problems (>200 jobs)**: HGS with large population and extended search
    ///
    /// All variants start with parallel construction of 5-6 diverse initial solutions.
    ///
    /// # Returns
    ///
    /// High-quality solution optimized for the problem size.
    pub fn solve_adaptive(&self) -> Result<Output> {
        use crate::algorithms::adaptive::ProblemFeatures;
        use crate::algorithms::meta::alns::ALNS;
        use crate::algorithms::meta::hgs::HGS;
        use crate::algorithms::solution_pool::SolutionPool;
        use crate::config::adaptive::*;
        use crate::config::solution_pool::*;

        let features = ProblemFeatures::extract(&self.input);
        let mut pool = SolutionPool::new(MAX_POOL_SIZE, MAX_ELITE_SIZE);

        let initial_solutions = ParallelConstruction::build_all(&self.input, &self.matrices)?;

        if initial_solutions.is_empty() {
            return Err(crate::Error::NoFeasibleSolution);
        }

        for sol in &initial_solutions {
            pool.add(sol.clone());
        }

        let solution = if features.num_jobs > LARGE_PROBLEM_JOBS {
            let mut hgs = HGS::new(
                HGS_POPULATION_LARGE,
                HGS_GENERATIONS_LARGE,
                HGS_ITERATIONS_LARGE,
                &self.matrices,
            );
            hgs.optimize(&self.input, initial_solutions)?
        } else if features.num_jobs < SMALL_PROBLEM_JOBS {
            let best_initial = initial_solutions
                .into_iter()
                .min_by_key(|s| s.cost)
                .unwrap();

            let mut alns = ALNS::new(ALNS_ITERATIONS_SMALL);
            alns.optimize(&best_initial, &self.input, &self.matrices)?
        } else {
            let mut hgs = HGS::new(
                HGS_POPULATION_MEDIUM,
                HGS_GENERATIONS_MEDIUM,
                HGS_ITERATIONS_MEDIUM,
                &self.matrices,
            );
            hgs.optimize(&self.input, initial_solutions)?
        };

        self.solution_to_output(solution)
    }

    fn solution_to_output(&self, mut solution: Solution) -> Result<Output> {
        use crate::models::output::*;

        for route_state in &mut solution.routes {
            let vehicle = self
                .input
                .vehicles
                .iter()
                .find(|v| v.id == route_state.vehicle_id)
                .ok_or_else(|| crate::Error::Internal("Vehicle not found".to_string()))?;

            crate::utils::depot::add_depot_steps(route_state, vehicle, &self.matrices)?;

            route_state.recalculate_totals(&vehicle.costs);
        }

        solution.cost = solution.routes.iter().map(|r| r.cost).sum();

        let mut routes = Vec::new();

        for route_state in &solution.routes {
            let vehicle = self
                .input
                .vehicles
                .iter()
                .find(|v| v.id == route_state.vehicle_id)
                .ok_or_else(|| crate::Error::Internal("Vehicle not found".to_string()))?;

            let mut steps = Vec::new();

            for step in &route_state.steps {
                let location = if step.location_index.is_some() {
                    if let Some(job_id) = step.job_id {
                        self.input
                            .jobs
                            .iter()
                            .find(|j| j.id == job_id)
                            .and_then(|j| j.location)
                    } else {
                        None
                    }
                } else {
                    None
                };

                let output_step = Step {
                    r#type: step.step_type,
                    arrival: step.arrival_time,
                    duration: step.duration_from_prev,
                    setup: step.setup_time,
                    service: step.service_time,
                    waiting_time: step.waiting_time,
                    violations: Vec::new(),
                    description: None,
                    location,
                    location_index: step.location_index,
                    id: step.job_id,
                    job: step.job_id,
                    load: Some(step.load_after.clone()),
                    distance: Some(step.distance_from_prev),
                    geometry: None,
                };
                steps.push(output_step);
            }

            let route = Route {
                vehicle: route_state.vehicle_id,
                steps,
                cost: route_state.cost,
                setup: route_state.setup_time,
                service: route_state.service_time,
                duration: route_state.duration,
                waiting_time: route_state.waiting_time,
                priority: route_state.priority,
                violations: Vec::new(),
                amount: None,
                delivery: None,
                pickup: None,
                description: vehicle.description.clone(),
                geometry: None,
                distance: Some(route_state.distance),
            };

            routes.push(route);
        }

        let unassigned = solution
            .unassigned
            .iter()
            .map(|u| UnassignedTask {
                id: u.job_id,
                r#type: TaskType::Job,
                description: None,
                location: None,
                location_index: None,
            })
            .collect();

        let summary = Summary {
            cost: solution.cost,
            routes: routes.len(),
            unassigned: solution.unassigned.len(),
            setup: routes.iter().map(|r| r.setup).sum(),
            service: routes.iter().map(|r| r.service).sum(),
            duration: routes.iter().map(|r| r.duration).sum(),
            waiting_time: routes.iter().map(|r| r.waiting_time).sum(),
            priority: solution.total_priority(),
            violations: Vec::new(),
            amount: None,
            delivery: None,
            pickup: None,
            distance: Some(routes.iter().filter_map(|r| r.distance).sum()),
        };

        Ok(Output::success(summary, routes, unassigned))
    }
}
