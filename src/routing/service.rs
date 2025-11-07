use crate::routing::provider::RoutingProvider;
use crate::routing::types::{Location, Matrix, Route, ReverseGeocodeResult};
use std::sync::Arc;

pub struct RoutingService {
    provider: Arc<dyn RoutingProvider + Send + Sync>,
}

impl RoutingService {
    pub fn new(provider: Arc<dyn RoutingProvider + Send + Sync>) -> Self {
        Self { provider }
    }
    
    pub async fn route(
        &self,
        from: Location,
        to: Location,
        profile: &str,
    ) -> crate::routing::provider::Result<Route> {
        self.provider.route(from, to, profile).await
    }
    
    pub async fn matrix(
        &self,
        locations: &[Location],
        profile: &str,
    ) -> crate::routing::provider::Result<Matrix> {
        self.provider.matrix(locations, profile).await
    }
    
    pub async fn batch_routes(
        &self,
        pairs: &[(Location, Location)],
        profile: &str,
    ) -> crate::routing::provider::Result<Vec<Route>> {
        let mut routes = Vec::with_capacity(pairs.len());
        
        for (from, to) in pairs {
            let route = self.route(*from, *to, profile).await?;
            routes.push(route);
        }
        
        Ok(routes)
    }
    
    pub async fn reverse_geocode(
        &self,
        location: Location,
    ) -> crate::routing::provider::Result<ReverseGeocodeResult> {
        self.provider.reverse_geocode(location).await
    }
}
