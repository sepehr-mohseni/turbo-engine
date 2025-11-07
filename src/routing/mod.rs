pub mod types;
pub mod provider;
pub mod osm;
pub mod service;
pub mod vrp_integration;
pub mod api;
pub mod db_provider;

pub use service::RoutingService;
pub use vrp_integration::{VrpRoutingIntegration, VrpMatrix};

pub use types::{Location, Matrix, Route, NearestPoint};
pub use provider::{RoutingProvider, RoutingError, Result};
pub use db_provider::DbRoutingProvider;
