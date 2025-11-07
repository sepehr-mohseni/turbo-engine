use tonic::{transport::Server, Request, Response, Status};
use std::time::{Instant, SystemTime};
use std::sync::Arc;

pub mod routing {
    tonic::include_proto!("routing");
}

use routing::{
    routing_service_server::{RoutingService, RoutingServiceServer},
    *,
};

use turbo_engine::{
    Solver, 
    models::input::Input,
    routing::{RoutingService as RoutingSvc, DbRoutingProvider, VrpRoutingIntegration, types::Location},
    ml::MlContext,
    db::{DbPool, establish_connection_pool},
};

fn algorithm_to_string(alg: routing::Algorithm) -> &'static str {
    match alg {
        routing::Algorithm::Unspecified => "Unspecified",
        routing::Algorithm::NearestNeighbor => "NearestNeighbor",
        routing::Algorithm::BestInsertionCheapest => "BestInsertionCheapest",
        routing::Algorithm::BestInsertionRegret => "BestInsertionRegret",
        routing::Algorithm::SavingsAlgorithm => "SavingsAlgorithm",
        routing::Algorithm::SweepAlgorithm => "SweepAlgorithm",
        routing::Algorithm::SolomonI1 => "SolomonI1",
        routing::Algorithm::LocalSearch => "LocalSearch",
        routing::Algorithm::Alns => "ALNS",
        routing::Algorithm::Hgs => "HGS",
        routing::Algorithm::Adaptive => "Adaptive",
        routing::Algorithm::SimulatedAnnealing => "SimulatedAnnealing",
        routing::Algorithm::TabuSearch => "TabuSearch",
    }
}

#[derive(Clone)]
pub struct RoutingServiceImpl {
    start_time: SystemTime,
    routing_service: Option<Arc<RoutingSvc>>,
    vrp_integration: Option<Arc<VrpRoutingIntegration>>,
    db_pool: Option<DbPool>,
}

#[tonic::async_trait]
impl RoutingService for RoutingServiceImpl {
    async fn optimize_routes(
        &self,
        request: Request<OptimizeRequest>,
    ) -> Result<Response<OptimizeResponse>, Status> {
        let req = request.into_inner();
        let start = Instant::now();
        
        let mut input: Input = serde_json::from_str(&req.input_json)
            .map_err(|e| Status::invalid_argument(format!("Invalid input JSON: {}", e)))?;
        
        if req.use_routing {
            if let Some(ref vrp_integration) = self.vrp_integration {
                let mut job_locations = Vec::new();
                let mut depot_locations = Vec::new();
                
                for job in &input.jobs {
                    if let Some(ref location) = job.location {
                        job_locations.push(turbo_engine::routing::types::Location {
                            lon: location.0,
                            lat: location.1,
                        });
                    }
                }
                
                for vehicle in &input.vehicles {
                    if let Some(ref start_location) = vehicle.start {
                        depot_locations.push(turbo_engine::routing::types::Location {
                            lon: start_location.0,
                            lat: start_location.1,
                        });
                    }
                }
                
                if !job_locations.is_empty() && !depot_locations.is_empty() {
                    match vrp_integration
                        .compute_vrp_matrix(&job_locations, &depot_locations, "car")
                        .await
                    {
                        Ok(mut vrp_matrix) => {
                            if req.use_ml {
                                if let Some(ref pool) = self.db_pool {
                                    let mut ml = MlContext::new(true, Some(pool.clone()));
                                    if ml.train_traffic_model().is_ok() {
                                        let traffic_factor = ml.predict_traffic("segment_avg");
                                        vrp_matrix.apply_traffic_factor(traffic_factor as f64 / 50.0);
                                    }
                                }
                            }
                            
                            let total_locations = depot_locations.len() + job_locations.len();
                            let mut distances = vec![vec![0; total_locations]; total_locations];
                            let mut durations = vec![vec![0; total_locations]; total_locations];
                            
                            for i in 0..total_locations {
                                for j in 0..total_locations {
                                    distances[i][j] = vrp_matrix.distance(i, j) as u64;
                                    durations[i][j] = vrp_matrix.duration(i, j) as u64;
                                }
                            }
                            
                            let matrix_set = turbo_engine::models::input::MatrixSet {
                                durations,
                                distances: Some(distances),
                                costs: None,
                            };
                            
                            let mut matrices_map = std::collections::HashMap::new();
                            matrices_map.insert("car".to_string(), matrix_set);
                            input.matrices = Some(matrices_map);
                            
                            for (idx, job) in input.jobs.iter_mut().enumerate() {
                                if job.location.is_some() {
                                    job.location_index = Some(depot_locations.len() + idx);
                                }
                            }
                            
                            for (idx, vehicle) in input.vehicles.iter_mut().enumerate() {
                                if vehicle.start.is_some() {
                                    vehicle.start_index = Some(idx);
                                }
                                if vehicle.end.is_some() {
                                    vehicle.end_index = Some(idx);
                                }
                            }
                        }
                        Err(e) => {
                            return Err(Status::internal(format!("Failed to compute routing matrix: {}", e)));
                        }
                    }
                }
            } else {
                return Err(Status::unavailable("Routing service not available but use_routing=true"));
            }
        }
        
        let solver = Solver::new(input)
            .map_err(|e| Status::invalid_argument(format!("Invalid input: {}", e)))?;
        
        let algorithm = req.algorithm();
        let output = match algorithm {
            routing::Algorithm::Unspecified => solver.solve_adaptive(),
            routing::Algorithm::NearestNeighbor => solver.solve_nearest_neighbor(),
            routing::Algorithm::BestInsertionCheapest => solver.solve_best_insertion_cheapest(),
            routing::Algorithm::BestInsertionRegret => solver.solve_best_insertion_regret(),
            routing::Algorithm::SavingsAlgorithm => solver.solve_savings(),
            routing::Algorithm::SweepAlgorithm => solver.solve_sweep(),
            routing::Algorithm::SolomonI1 => solver.solve_solomon_i1(),
            routing::Algorithm::LocalSearch => solver.solve_with_local_search(),
            routing::Algorithm::Alns => solver.solve_with_optimization(),
            routing::Algorithm::Hgs => solver.solve_with_hgs(),
            routing::Algorithm::Adaptive => solver.solve_adaptive(),
            routing::Algorithm::SimulatedAnnealing => solver.solve_with_simulated_annealing(),
            routing::Algorithm::TabuSearch => solver.solve_with_tabu_search(),
        }
        .map_err(|e| Status::internal(format!("Optimization failed: {}", e)))?;
        
        let computation_time = start.elapsed().as_secs_f64();
        
        let total_routes = output.routes.len() as i32;
        let total_jobs_assigned = output.routes.iter()
            .map(|r| r.steps.iter().filter(|s| s.job.is_some()).count() as i32)
            .sum();
        let total_jobs_unassigned = output.unassigned.len() as i32;
        
        let metadata = Some(OptimizationMetadata {
            algorithm_used: algorithm_to_string(req.algorithm()).to_string(),
            computation_time_seconds: computation_time,
            total_routes,
            total_jobs_assigned,
            total_jobs_unassigned,
            total_cost: output.summary.cost as i64,
            total_distance: output.summary.distance.unwrap_or(0) as i64,
            total_duration: output.summary.duration as i64,
        });
        
        let output_json = serde_json::to_string_pretty(&output)
            .map_err(|e| Status::internal(format!("Failed to serialize output: {}", e)))?;
        
        Ok(Response::new(OptimizeResponse {
            output_json,
            metadata,
        }))
    }
    
    async fn get_algorithms(
        &self,
        _request: Request<AlgorithmsRequest>,
    ) -> Result<Response<AlgorithmsResponse>, Status> {
        let algorithms = vec![
            AlgorithmInfo {
                id: Algorithm::NearestNeighbor as i32,
                name: "Nearest Neighbor".to_string(),
                description: "Greedy construction heuristic".to_string(),
                r#type: AlgorithmType::ConstructionHeuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::BestInsertionCheapest as i32,
                name: "Best Insertion (Cheapest)".to_string(),
                description: "Inserts jobs at minimum cost positions".to_string(),
                r#type: AlgorithmType::ConstructionHeuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::BestInsertionRegret as i32,
                name: "Best Insertion (Regret)".to_string(),
                description: "Inserts jobs based on regret values".to_string(),
                r#type: AlgorithmType::ConstructionHeuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::SavingsAlgorithm as i32,
                name: "Savings Algorithm".to_string(),
                description: "Clarke-Wright savings-based construction".to_string(),
                r#type: AlgorithmType::ConstructionHeuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::SweepAlgorithm as i32,
                name: "Sweep Algorithm".to_string(),
                description: "Polar angle-based clustering construction".to_string(),
                r#type: AlgorithmType::ConstructionHeuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::SolomonI1 as i32,
                name: "Solomon I1".to_string(),
                description: "Time-window aware insertion heuristic".to_string(),
                r#type: AlgorithmType::ConstructionHeuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::LocalSearch as i32,
                name: "Local Search".to_string(),
                description: "Iterative improvement with auto-granular search for large problems".to_string(),
                r#type: AlgorithmType::LocalSearchType as i32,
            },
            AlgorithmInfo {
                id: Algorithm::Alns as i32,
                name: "ALNS".to_string(),
                description: "Adaptive Large Neighborhood Search with move caching".to_string(),
                r#type: AlgorithmType::Metaheuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::Hgs as i32,
                name: "HGS".to_string(),
                description: "Hybrid Genetic Search with solution pool and diverse parent selection".to_string(),
                r#type: AlgorithmType::Metaheuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::Adaptive as i32,
                name: "Adaptive".to_string(),
                description: "Auto-selects best algorithm (HGS/ALNS/Local Search) based on problem size and characteristics".to_string(),
                r#type: AlgorithmType::Hybrid as i32,
            },
            AlgorithmInfo {
                id: Algorithm::SimulatedAnnealing as i32,
                name: "Simulated Annealing".to_string(),
                description: "Probabilistic metaheuristic with local search".to_string(),
                r#type: AlgorithmType::Metaheuristic as i32,
            },
            AlgorithmInfo {
                id: Algorithm::TabuSearch as i32,
                name: "Tabu Search".to_string(),
                description: "Memory-based metaheuristic with local search".to_string(),
                r#type: AlgorithmType::Metaheuristic as i32,
            },
        ];
        
        Ok(Response::new(AlgorithmsResponse { algorithms }))
    }
    
    async fn validate_routes(
        &self,
        request: Request<ValidateRequest>,
    ) -> Result<Response<ValidateResponse>, Status> {
        let req = request.into_inner();
        
        let input: Input = match serde_json::from_str(&req.input_json) {
            Ok(i) => i,
            Err(e) => {
                return Ok(Response::new(ValidateResponse {
                    is_valid: false,
                    errors: vec![format!("Invalid JSON: {}", e)],
                    warnings: vec![],
                }));
            }
        };
        
        match input.validate() {
            Ok(_) => Ok(Response::new(ValidateResponse {
                is_valid: true,
                errors: vec![],
                warnings: vec![],
            })),
            Err(e) => Ok(Response::new(ValidateResponse {
                is_valid: false,
                errors: vec![e.to_string()],
                warnings: vec![],
            })),
        }
    }
    
    async fn health_check(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        let uptime = SystemTime::now()
            .duration_since(self.start_time)
            .unwrap_or_default()
            .as_secs() as i64;
        
        Ok(Response::new(HealthResponse {
            status: "healthy".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            uptime_seconds: uptime,
        }))
    }

    async fn compute_route(
        &self,
        request: Request<RouteRequest>,
    ) -> Result<Response<RouteResponse>, Status> {
        let routing_service = self.routing_service.as_ref()
            .ok_or_else(|| Status::unavailable("Routing service not available"))?;
        
        let req = request.into_inner();
        let origin_coord = req.origin.ok_or_else(|| Status::invalid_argument("Origin is required"))?;
        let dest_coord = req.destination.ok_or_else(|| Status::invalid_argument("Destination is required"))?;
        
        let origin = Location { 
            lon: origin_coord.lon, 
            lat: origin_coord.lat 
        };
        let destination = Location { 
            lon: dest_coord.lon, 
            lat: dest_coord.lat 
        };
        
        let profile = req.profile.unwrap_or_else(|| "car".to_string());
        
        let route_result = routing_service.route(origin, destination, &profile)
            .await
            .map_err(|e| Status::internal(format!("Routing failed: {}", e)))?;
        
        let geometry = route_result.geometry.unwrap_or_default().into_iter()
            .map(|(lon, lat)| Coordinate { lon, lat })
            .collect();
        
        Ok(Response::new(RouteResponse {
            distance: route_result.distance,
            duration: route_result.duration,
            geometry,
        }))
    }

    async fn compute_matrix(
        &self,
        request: Request<MatrixRequest>,
    ) -> Result<Response<MatrixResponse>, Status> {
        let routing_service = self.routing_service.as_ref()
            .ok_or_else(|| Status::unavailable("Routing service not available"))?;
        
        let req = request.into_inner();
        
        if req.sources.is_empty() {
            return Err(Status::invalid_argument("Sources cannot be empty"));
        }
        if req.destinations.is_empty() {
            return Err(Status::invalid_argument("Destinations cannot be empty"));
        }
        
        let mut all_locations: Vec<Location> = Vec::new();
        for c in &req.sources {
            all_locations.push(Location { lon: c.lon, lat: c.lat });
        }
        for c in &req.destinations {
            if !req.sources.iter().any(|s| s.lon == c.lon && s.lat == c.lat) {
                all_locations.push(Location { lon: c.lon, lat: c.lat });
            }
        }
        
        let profile = req.profile.unwrap_or_else(|| "car".to_string());
        
        let matrix_result = routing_service.matrix(&all_locations, &profile)
            .await
            .map_err(|e| Status::internal(format!("Matrix computation failed: {}", e)))?;
        
        let num_sources = req.sources.len();
        let num_destinations = req.destinations.len();
        
        let mut distances = Vec::new();
        let mut durations = Vec::new();
        
        for i in 0..num_sources {
            for j in 0..num_destinations {
                distances.push(matrix_result.distances[i][j]);
                durations.push(matrix_result.durations[i][j]);
            }
        }
        
        Ok(Response::new(MatrixResponse {
            distances,
            durations,
            num_sources: num_sources as i32,
            num_destinations: num_destinations as i32,
        }))
    }

    async fn reverse_geocode(
        &self,
        request: Request<ReverseGeocodeRequest>,
    ) -> Result<Response<ReverseGeocodeResponse>, Status> {
        let routing_service = self.routing_service.as_ref()
            .ok_or_else(|| Status::unavailable("Routing service not available"))?;
        
        let req = request.into_inner();
        let location = Location { 
            lon: req.lon, 
            lat: req.lat 
        };
        
        let result = routing_service.reverse_geocode(location)
            .await
            .map_err(|e| Status::internal(format!("Reverse geocoding failed: {}", e)))?;
        
        Ok(Response::new(ReverseGeocodeResponse {
            snapped_coordinate: Some(Coordinate {
                lon: result.snapped_location.lon,
                lat: result.snapped_location.lat,
            }),
            distance_meters: result.distance_meters,
        }))
    }

    async fn get_routing_stats(
        &self,
        _request: Request<RoutingStatsRequest>,
    ) -> Result<Response<RoutingStatsResponse>, Status> {
        let is_available = self.routing_service.is_some();
        Ok(Response::new(RoutingStatsResponse {
            router_type: if is_available { "database".to_string() } else { "none".to_string() },
            total_nodes: 0,
            total_edges: 0,
            is_available,
        }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    
    let addr = "0.0.0.0:50051".parse()?;
    
    let pool = establish_connection_pool();
    
    let db_provider = Arc::new(DbRoutingProvider::new(pool.clone()));
    let routing_service = Arc::new(RoutingSvc::new(db_provider.clone()));
    let vrp_integration = Arc::new(VrpRoutingIntegration::new(routing_service.clone()));
    
    println!("🗺️  Database-backed routing initialized");
    
    let service = RoutingServiceImpl {
        start_time: SystemTime::now(),
        routing_service: Some(routing_service),
        vrp_integration: Some(vrp_integration),
        db_pool: Some(pool),
    };

    println!("🚀 TurboTrack gRPC Server listening on {}", addr);
    
    Server::builder()
        .add_service(RoutingServiceServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}
