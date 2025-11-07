use async_trait::async_trait;
use thiserror::Error;
use crate::routing::types::{Location, Matrix, NearestPoint, Route, ReverseGeocodeResult};

#[derive(Debug, Error)]
pub enum RoutingError {
    #[error("No route found")]
    NoRouteFound,
    
    #[error("Location not in graph")]
    LocationNotInGraph,
    
    #[error("Invalid profile: {0}")]
    InvalidProfile(String),
    
    #[error("Graph not loaded")]
    GraphNotLoaded,
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, RoutingError>;

#[async_trait]
pub trait RoutingProvider: Send + Sync {
    async fn route(
        &self,
        from: Location,
        to: Location,
        profile: &str,
    ) -> Result<Route>;
    
    async fn matrix(
        &self,
        locations: &[Location],
        profile: &str,
    ) -> Result<Matrix>;
    
    async fn nearest(
        &self,
        location: Location,
    ) -> Result<NearestPoint>;
    
    async fn reverse_geocode(
        &self,
        location: Location,
    ) -> Result<ReverseGeocodeResult>;
}
