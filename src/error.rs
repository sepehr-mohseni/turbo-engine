//! Error types for the TurboTrack VRP engine.

use thiserror::Error;

/// Errors that can occur during VRP solving.
#[derive(Error, Debug)]
pub enum Error {
    /// Input validation failed (duplicate IDs, invalid constraints, etc.)
    #[error("Input validation error: {0}")]
    InvalidInput(String),

    /// A constraint was violated during optimization
    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    /// No feasible solution could be found for the problem
    #[error("No feasible solution found")]
    NoFeasibleSolution,

    /// Distance/duration matrix has incorrect dimensions or data
    #[error("Matrix dimension mismatch: {0}")]
    MatrixError(String),

    /// Error from the routing engine (OSM, contraction hierarchies, etc.)
    #[error("Routing engine error: {0}")]
    RoutingError(String),

    /// JSON parsing/serialization error
    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// I/O error (file access, network, etc.)
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// Internal error that shouldn't normally occur
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type alias using our Error type.
pub type Result<T> = std::result::Result<T, Error>;
