use crate::routing::types::{Location, Matrix};
use crate::routing::RoutingService;
use std::sync::Arc;

pub struct VrpRoutingIntegration {
    routing_service: Arc<RoutingService>,
}

impl VrpRoutingIntegration {
    pub fn new(routing_service: Arc<RoutingService>) -> Self {
        Self { routing_service }
    }
    
    pub async fn compute_vrp_matrix(
        &self,
        job_locations: &[Location],
        depot_locations: &[Location],
        profile: &str,
    ) -> crate::routing::provider::Result<VrpMatrix> {
        let mut all_locations = Vec::with_capacity(depot_locations.len() + job_locations.len());
        all_locations.extend_from_slice(depot_locations);
        all_locations.extend_from_slice(job_locations);
        
        let matrix = self.routing_service.matrix(&all_locations, profile).await?;
        
        Ok(VrpMatrix {
            matrix,
            num_depots: depot_locations.len(),
            num_jobs: job_locations.len(),
        })
    }
    
    pub async fn compute_distance_duration(
        &self,
        from: Location,
        to: Location,
        profile: &str,
    ) -> crate::routing::provider::Result<(f64, f64)> {
        let route = self.routing_service.route(from, to, profile).await?;
        Ok((route.distance, route.duration))
    }
    
    pub async fn validate_locations(
        &self,
        locations: &[Location],
        profile: &str,
    ) -> crate::routing::provider::Result<Vec<bool>> {
        let mut valid = Vec::with_capacity(locations.len());
        
        if locations.is_empty() {
            return Ok(valid);
        }
        
        let first = locations[0];
        
        for location in locations {
            match self.routing_service.route(first, *location, profile).await {
                Ok(_) => valid.push(true),
                Err(_) => valid.push(false),
            }
        }
        
        Ok(valid)
    }
}

#[derive(Debug, Clone)]
pub struct VrpMatrix {
    pub matrix: Matrix,
    pub num_depots: usize,
    pub num_jobs: usize,
}

impl VrpMatrix {
    pub fn distance(&self, from: usize, to: usize) -> f64 {
        if from < self.matrix.distances.len() && to < self.matrix.distances[from].len() {
            self.matrix.distances[from][to]
        } else {
            f64::INFINITY
        }
    }
    
    pub fn duration(&self, from: usize, to: usize) -> f64 {
        if from < self.matrix.durations.len() && to < self.matrix.durations[from].len() {
            self.matrix.durations[from][to]
        } else {
            f64::INFINITY
        }
    }
    
    pub fn depot_to_job_distance(&self, depot_idx: usize, job_idx: usize) -> f64 {
        let matrix_job_idx = self.num_depots + job_idx;
        self.distance(depot_idx, matrix_job_idx)
    }
    
    pub fn depot_to_job_duration(&self, depot_idx: usize, job_idx: usize) -> f64 {
        let matrix_job_idx = self.num_depots + job_idx;
        self.duration(depot_idx, matrix_job_idx)
    }
    
    pub fn job_to_job_distance(&self, from_job: usize, to_job: usize) -> f64 {
        let from_idx = self.num_depots + from_job;
        let to_idx = self.num_depots + to_job;
        self.distance(from_idx, to_idx)
    }
    
    pub fn job_to_job_duration(&self, from_job: usize, to_job: usize) -> f64 {
        let from_idx = self.num_depots + from_job;
        let to_idx = self.num_depots + to_job;
        self.duration(from_idx, to_idx)
    }
    
    pub fn job_to_depot_distance(&self, job_idx: usize, depot_idx: usize) -> f64 {
        let matrix_job_idx = self.num_depots + job_idx;
        self.distance(matrix_job_idx, depot_idx)
    }
    
    pub fn job_to_depot_duration(&self, job_idx: usize, depot_idx: usize) -> f64 {
        let matrix_job_idx = self.num_depots + job_idx;
        self.duration(matrix_job_idx, depot_idx)
    }
    
    pub fn apply_traffic_factor(&mut self, factor: f64) {
        for row in &mut self.matrix.durations {
            for duration in row {
                *duration *= factor;
            }
        }
    }
}
