//! Configuration constants for VRP algorithms.
//!
//! This module centralizes all magic numbers and tunable parameters used
//! throughout the VRP engine.

/// Default granular search threshold multiplier (beta parameter).
///
/// Granular search is enabled for problems with >100 jobs.
/// The threshold is computed as: `average_distance * GRANULAR_THRESHOLD_BETA`
pub const GRANULAR_THRESHOLD_BETA: f64 = 1.5;

/// Minimum problem size to enable granular search.
pub const GRANULAR_SEARCH_MIN_JOBS: usize = 100;

/// Default speed for distance-to-duration conversion (km/h).
pub const DEFAULT_SPEED_KMH: f64 = 50.0;

/// Maximum number of local search rounds in `solve_with_local_search`.
pub const LOCAL_SEARCH_MAX_ROUNDS: usize = 5;

/// Problem size threshold for algorithm selection.
pub mod adaptive {
    /// Small problem threshold (uses ALNS).
    pub const SMALL_PROBLEM_JOBS: usize = 50;
    
    /// Large problem threshold (uses intensive HGS).
    pub const LARGE_PROBLEM_JOBS: usize = 200;
    
    // ALNS parameters for small problems
    pub const ALNS_ITERATIONS_SMALL: usize = 500;
    
    // HGS parameters for medium problems  
    pub const HGS_POPULATION_MEDIUM: usize = 50;
    pub const HGS_GENERATIONS_MEDIUM: usize = 10;
    pub const HGS_ITERATIONS_MEDIUM: usize = 1000;
    
    // HGS parameters for large problems
    pub const HGS_POPULATION_LARGE: usize = 100;
    pub const HGS_GENERATIONS_LARGE: usize = 20;
    pub const HGS_ITERATIONS_LARGE: usize = 2000;
}

/// Simulated Annealing default parameters.
pub mod simulated_annealing {
    /// Initial temperature.
    pub const INITIAL_TEMPERATURE: f64 = 10000.0;
    
    /// Cooling rate (geometric cooling).
    pub const COOLING_RATE: f64 = 0.995;
    
    /// Minimum temperature (termination criterion).
    pub const MIN_TEMPERATURE: f64 = 0.1;
    
    /// Iterations per temperature level.
    pub const ITERATIONS_PER_TEMP: usize = 100;
}

/// Tabu Search default parameters.
pub mod tabu_search {
    /// Tabu tenure (number of iterations a move remains tabu).
    pub const TABU_TENURE: usize = 10;
    
    /// Maximum iterations without improvement before termination.
    pub const MAX_ITERATIONS: usize = 1000;
    
    /// Enable aspiration criterion (allow tabu moves if they improve best).
    pub const ASPIRATION_ENABLED: bool = true;
}

/// ALNS (Adaptive Large Neighborhood Search) parameters.
pub mod alns {
    /// Default number of iterations.
    pub const DEFAULT_ITERATIONS: usize = 1000;
    
    /// Segment parameter for destroy operations.
    pub const SEGMENT_SIZE_MIN: usize = 1;
    pub const SEGMENT_SIZE_MAX: usize = 10;
    
    /// Noise parameter for diversification.
    pub const NOISE_FACTOR: f64 = 0.025;
    
    /// Weight adjustment parameters.
    pub const WEIGHT_ADJUSTMENT_FACTOR: f64 = 0.1;
    pub const REACTION_FACTOR: f64 = 0.8;
}

/// HGS (Hybrid Genetic Search) parameters.
pub mod hgs {
    /// Minimum population size.
    pub const MIN_POPULATION_SIZE: usize = 25;
    
    /// Maximum population size.
    pub const MAX_POPULATION_SIZE: usize = 100;
    
    /// Number of elite individuals to preserve.
    pub const ELITE_SIZE: usize = 5;
    
    /// Diversity threshold for population management.
    pub const DIVERSITY_THRESHOLD: f64 = 0.1;
}

/// Or-opt neighborhood parameters.
pub mod or_opt {
    /// Maximum segment size for or-opt moves.
    pub const MAX_SEGMENT_SIZE: usize = 3;
}

/// Cross-exchange neighborhood parameters.
pub mod cross_exchange {
    /// Maximum segment size for first route.
    pub const MAX_SEGMENT_K1: usize = 3;
    
    /// Maximum segment size for second route.
    pub const MAX_SEGMENT_K2: usize = 3;
}

/// Ejection chains parameters.
pub mod ejection_chains {
    /// Maximum chain length to explore.
    pub const MAX_CHAIN_LENGTH: usize = 3;
}

/// Solution pool parameters.
pub mod solution_pool {
    /// Maximum number of solutions to keep in pool.
    pub const MAX_POOL_SIZE: usize = 10;
    
    /// Maximum number of elite solutions.
    pub const MAX_ELITE_SIZE: usize = 5;
}

/// Default vehicle capacity when not specified.
pub const DEFAULT_VEHICLE_CAPACITY: u32 = 100;

/// Default time window if not specified.
pub const DEFAULT_TIME_WINDOW_START: u64 = 0;
pub const DEFAULT_TIME_WINDOW_END: u64 = 86400; // 24 hours in seconds

/// Matrix operations.
pub mod matrix {
    /// Maximum matrix dimension (safety check).
    pub const MAX_MATRIX_SIZE: usize = 10000;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_constants_are_reasonable() {
        assert!(GRANULAR_THRESHOLD_BETA > 0.0);
        assert!(DEFAULT_SPEED_KMH > 0.0);
        assert!(LOCAL_SEARCH_MAX_ROUNDS > 0);
        assert!(adaptive::SMALL_PROBLEM_JOBS < adaptive::LARGE_PROBLEM_JOBS);
    }
}
