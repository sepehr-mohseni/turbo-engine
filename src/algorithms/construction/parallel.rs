use crate::models::input::Input;
use crate::models::solution::Solution;
use crate::algorithms::construction::{NearestNeighborConstructor, InsertionConstructor, SavingsConstructor, SweepConstructor, SolomonI1Constructor};
use crate::utils::matrix::MatrixSet;
use crate::Result;
use std::collections::HashMap;
use rayon::prelude::*;

pub struct ParallelConstruction;

impl ParallelConstruction {
    pub fn build_best(
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<Solution> {
        let constructors: Vec<Box<dyn Fn() -> Result<Solution> + Send + Sync>> = vec![
            Box::new(|| NearestNeighborConstructor::construct(input, matrices)),
            Box::new(|| InsertionConstructor::construct(input, matrices)),
            Box::new(|| SavingsConstructor::construct(input, matrices)),
            Box::new(|| SweepConstructor::new().build(input, matrices)),
            Box::new(|| SolomonI1Constructor::new().build(input, matrices)),
        ];

        let solutions: Vec<Solution> = constructors
            .par_iter()
            .filter_map(|constructor| constructor().ok())
            .collect();

        solutions
            .into_iter()
            .min_by_key(|s| s.cost)
            .ok_or(crate::Error::NoFeasibleSolution)
    }

    pub fn build_all(
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<Vec<Solution>> {
        let constructors: Vec<Box<dyn Fn() -> Result<Solution> + Send + Sync>> = vec![
            Box::new(|| NearestNeighborConstructor::construct(input, matrices)),
            Box::new(|| InsertionConstructor::construct(input, matrices)),
            Box::new(|| SavingsConstructor::construct(input, matrices)),
            Box::new(|| SweepConstructor::new().build(input, matrices)),
            Box::new(|| SolomonI1Constructor::new().build(input, matrices)),
        ];

        let solutions: Vec<Solution> = constructors
            .par_iter()
            .filter_map(|constructor| constructor().ok())
            .collect();

        if solutions.is_empty() {
            Err(crate::Error::NoFeasibleSolution)
        } else {
            Ok(solutions)
        }
    }

    pub fn build_with_variants(
        input: &Input,
        matrices: &HashMap<String, MatrixSet>,
    ) -> Result<Vec<Solution>> {
        use crate::algorithms::construction::insertion::InsertionType;

        let constructors: Vec<Box<dyn Fn() -> Result<Solution> + Send + Sync>> = vec![
            Box::new(|| NearestNeighborConstructor::construct(input, matrices)),
            Box::new(|| InsertionConstructor::construct_with_type(input, matrices, InsertionType::Cheapest)),
            Box::new(|| InsertionConstructor::construct_with_type(input, matrices, InsertionType::Regret)),
            Box::new(|| SavingsConstructor::construct(input, matrices)),
            Box::new(|| SweepConstructor::new().build(input, matrices)),
            Box::new(|| SolomonI1Constructor::new().build(input, matrices)),
        ];

        let solutions: Vec<Solution> = constructors
            .par_iter()
            .filter_map(|constructor| constructor().ok())
            .collect();

        if solutions.is_empty() {
            Err(crate::Error::NoFeasibleSolution)
        } else {
            Ok(solutions)
        }
    }
}
