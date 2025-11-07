use crate::models::solution::Solution;
use crate::models::input::Input;
use crate::utils::matrix::MatrixSet;
use crate::algorithms::local_search::first_improvement::FirstImprovement;
use crate::algorithms::solution_pool::SolutionPool;
use crate::Result;
use std::collections::HashMap;
use rand::Rng;

#[derive(Clone)]
pub struct Individual {
    pub solution: Solution,
    pub fitness: f64,
    pub diversity: f64,
    pub rank: usize,
}

impl Individual {
    pub fn new(solution: Solution) -> Self {
        let fitness = solution.cost as f64;
        Self {
            solution,
            fitness,
            diversity: 0.0,
            rank: 0,
        }
    }
    
    pub fn biased_fitness(&self, elite_size: usize, diversity_weight: f64) -> f64 {
        if self.rank < elite_size {
            self.fitness
        } else {
            self.fitness * (1.0 - diversity_weight) + self.diversity * diversity_weight
        }
    }
}

pub struct Population {
    pub individuals: Vec<Individual>,
    pub feasible: Vec<Individual>,
    pub infeasible: Vec<Individual>,
    pub max_size: usize,
    pub elite_size: usize,
}

impl Population {
    pub fn new(max_size: usize, elite_size: usize) -> Self {
        Self {
            individuals: Vec::new(),
            feasible: Vec::new(),
            infeasible: Vec::new(),
            max_size,
            elite_size,
        }
    }
    
    pub fn add(&mut self, individual: Individual) {
        if self.is_feasible(&individual) {
            self.feasible.push(individual.clone());
        } else {
            self.infeasible.push(individual.clone());
        }
        self.individuals.push(individual);
        
        if self.individuals.len() > self.max_size {
            self.remove_worst();
        }
    }
    
    fn is_feasible(&self, individual: &Individual) -> bool {
        individual.solution.unassigned.is_empty()
    }
    
    fn remove_worst(&mut self) {
        self.update_diversity();
        self.update_ranks();
        
        self.feasible.sort_by(|a, b| {
            b.biased_fitness(self.elite_size, 0.3)
                .partial_cmp(&a.biased_fitness(self.elite_size, 0.3))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        
        self.infeasible.sort_by(|a, b| {
            b.biased_fitness(self.elite_size, 0.3)
                .partial_cmp(&a.biased_fitness(self.elite_size, 0.3))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        
        if self.feasible.len() > self.max_size / 2 {
            self.feasible.pop();
        } else if !self.infeasible.is_empty() {
            self.infeasible.pop();
        }
        
        self.individuals.clear();
        self.individuals.extend(self.feasible.iter().cloned());
        self.individuals.extend(self.infeasible.iter().cloned());
    }
    
    fn update_diversity(&mut self) {
        for i in 0..self.individuals.len() {
            let mut min_distance = f64::MAX;
            for j in 0..self.individuals.len() {
                if i != j {
                    let dist = self.distance(&self.individuals[i], &self.individuals[j]);
                    if dist < min_distance {
                        min_distance = dist;
                    }
                }
            }
            self.individuals[i].diversity = min_distance;
        }
    }
    
    fn distance(&self, ind1: &Individual, ind2: &Individual) -> f64 {
        let mut diff_count = 0;
        let total = ind1.solution.routes.len().max(ind2.solution.routes.len());
        
        for i in 0..total.min(ind1.solution.routes.len()).min(ind2.solution.routes.len()) {
            if ind1.solution.routes[i].vehicle_id != ind2.solution.routes[i].vehicle_id {
                diff_count += 1;
            }
        }
        
        diff_count as f64 / total.max(1) as f64
    }
    
    fn update_ranks(&mut self) {
        self.individuals.sort_by(|a, b| {
            a.fitness.partial_cmp(&b.fitness).unwrap_or(std::cmp::Ordering::Equal)
        });
        
        for (rank, individual) in self.individuals.iter_mut().enumerate() {
            individual.rank = rank;
        }
    }
    
    pub fn select_parent(&self) -> &Individual {
        let mut rng = rand::thread_rng();
        let idx = rng.gen_range(0..self.individuals.len().min(self.elite_size * 2));
        &self.individuals[idx]
    }
    
    pub fn best(&self) -> Option<&Individual> {
        self.feasible.iter().min_by(|a, b| {
            a.fitness.partial_cmp(&b.fitness).unwrap_or(std::cmp::Ordering::Equal)
        })
    }
}

pub struct HGS {
    population: Population,
    matrices: HashMap<String, MatrixSet>,
    max_iterations: usize,
    no_improvement_limit: usize,
    solution_pool: SolutionPool,
    use_pool: bool,
}

impl HGS {
    pub fn new(
        pop_size: usize,
        elite_size: usize,
        max_iterations: usize,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Self {
        Self {
            population: Population::new(pop_size, elite_size),
            matrices: matrices.clone(),
            max_iterations,
            no_improvement_limit: max_iterations / 10,
            solution_pool: SolutionPool::new(20, 5),
            use_pool: true,
        }
    }

    pub fn with_pool(mut self, max_size: usize, elite_size: usize) -> Self {
        self.solution_pool = SolutionPool::new(max_size, elite_size);
        self
    }

    pub fn disable_pool(mut self) -> Self {
        self.use_pool = false;
        self
    }
    
    pub fn optimize(&mut self, _input: &Input, initial_solutions: Vec<Solution>) -> Result<Solution> {
        for solution in initial_solutions {
            let mut individual = Individual::new(solution.clone());
            self.educate(&mut individual)?;
            self.population.add(individual);
            if self.use_pool {
                self.solution_pool.add(solution);
            }
        }
        
        let mut best_cost = f64::MAX;
        let mut no_improvement_count = 0;
        
        for iteration in 0..self.max_iterations {
            let (parent1, parent2) = if self.use_pool && iteration % 5 == 0 {
                if let Some((sol1, sol2)) = self.solution_pool.get_diverse_pair() {
                    (Individual::new(sol1.clone()), Individual::new(sol2.clone()))
                } else {
                    (self.population.select_parent().clone(), self.population.select_parent().clone())
                }
            } else {
                (self.population.select_parent().clone(), self.population.select_parent().clone())
            };
            
            let mut offspring = self.crossover(&parent1, &parent2)?;
            self.educate(&mut offspring)?;
            
            if offspring.fitness < best_cost {
                best_cost = offspring.fitness;
                no_improvement_count = 0;
                if self.use_pool {
                    self.solution_pool.add(offspring.solution.clone());
                }
            } else {
                no_improvement_count += 1;
            }
            
            self.population.add(offspring);
            
            if no_improvement_count > self.no_improvement_limit {
                break;
            }
            
            if iteration % 100 == 0 && iteration > 0 {
                self.diversify()?;
            }
        }
        
        self.population.best()
            .map(|ind| ind.solution.clone())
            .ok_or_else(|| crate::Error::NoFeasibleSolution)
    }
    
    fn crossover(&self, parent1: &Individual, parent2: &Individual) -> Result<Individual> {
        let mut offspring_routes = Vec::new();
        let mut used_jobs = std::collections::HashSet::new();
        
        let mut rng = rand::thread_rng();
        
        for i in 0..parent1.solution.routes.len() {
            let use_parent1 = rng.gen_bool(0.5);
            
            let parent_route = if use_parent1 {
                parent1.solution.routes.get(i)
            } else {
                parent2.solution.routes.get(i)
            };
            
            if let Some(route) = parent_route {
                let mut new_route = route.clone();
                new_route.steps.retain(|step| {
                    if let Some(job_id) = step.job_id {
                        if used_jobs.contains(&job_id) {
                            false
                        } else {
                            used_jobs.insert(job_id);
                            true
                        }
                    } else {
                        true
                    }
                });
                
                if !new_route.steps.is_empty() {
                    offspring_routes.push(new_route);
                }
            }
        }
        
        let mut offspring_solution = Solution {
            routes: offspring_routes,
            unassigned: parent1.solution.unassigned.clone(),
            cost: 0,
        };
        
        offspring_solution.calculate_total_cost();
        
        Ok(Individual::new(offspring_solution))
    }
    
    fn educate(&self, individual: &mut Individual) -> Result<()> {
        FirstImprovement::improve(&mut individual.solution, &self.matrices, 10)?;
        individual.fitness = individual.solution.cost as f64;
        Ok(())
    }
    
    fn diversify(&mut self) -> Result<()> {
        let keep_count = self.population.elite_size;
        let to_remove = self.population.individuals.len().saturating_sub(keep_count);
        
        for _ in 0..to_remove {
            if self.population.individuals.len() > keep_count {
                let worst_idx = self.population.individuals.len() - 1;
                self.population.individuals.remove(worst_idx);
            }
        }
        
        self.population.feasible.retain(|ind| {
            self.population.individuals.iter().any(|i| {
                (i.fitness - ind.fitness).abs() < 0.01
            })
        });
        
        self.population.infeasible.retain(|ind| {
            self.population.individuals.iter().any(|i| {
                (i.fitness - ind.fitness).abs() < 0.01
            })
        });
        
        Ok(())
    }
}

