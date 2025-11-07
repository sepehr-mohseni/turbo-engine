//! # TurboEngine VRP
//!
//! A high-performance Vehicle Routing Problem (VRP) optimization engine written in Rust.
//!
//! ## Features
//!
//! - **Multiple Algorithms**: 12+ algorithms from construction heuristics to state-of-the-art metaheuristics
//! - **Adaptive Solving**: Automatically selects the best algorithm based on problem size
//! - **Real Routing**: Integration with OpenStreetMap and contraction hierarchies
//! - **Machine Learning**: Traffic prediction and route quality learning
//! - **High Performance**: Parallel construction, granular search, delta evaluation
//! - **RESTful & gRPC APIs**: Easy integration with any language
//!
//! ## Quick Start
//!
//! ```no_run
//! use turbo_engine::{Solver, io};
//! use std::io::stdin;
//!
//! // Parse input from stdin
//! let input = io::parse_input(stdin()).unwrap();
//!
//! // Create solver and solve adaptively
//! let solver = Solver::new(input).unwrap();
//! let output = solver.solve_adaptive().unwrap();
//!
//! // Write output to stdout
//! io::write_output(std::io::stdout(), &output).unwrap();
//! ```
//!
//! ## Algorithm Selection
//!
//! - **Construction Heuristics**: Fast initial solutions
//!   - Nearest Neighbor, Best Insertion, Savings, Sweep, Solomon I1
//!
//! - **Local Search**: Iterative improvement
//!   - 2-opt, Relocate, Exchange, Or-opt, Cross-exchange, Ejection Chains
//!
//! - **Metaheuristics**: High-quality solutions
//!   - ALNS (Adaptive Large Neighborhood Search)
//!   - HGS (Hybrid Genetic Search)
//!   - Simulated Annealing, Tabu Search
//!
//! - **Adaptive**: Automatically selects based on problem size (recommended)
//!
//! ## Modules
//!
//! - [`algorithms`] - VRP solving algorithms
//! - [`models`] - Data structures for input/output
//! - [`solver`] - Main solver interface
//! - [`io`] - JSON parsing and serialization
//! - [`routing`] - Real-world routing integration
//! - [`utils`] - Distance calculations, matrices, constraints
//! - [`error`] - Error types

pub mod algorithms;
pub mod config;
pub mod db;
pub mod error;
pub mod io;
pub mod ml;
pub mod models;
pub mod routing;
pub mod solver;
pub mod utils;

pub use error::{Error, Result};
pub use models::input::Input;
pub use models::output::Output;
pub use solver::Solver;
