use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Instant, SystemTime};
use std::collections::HashMap;

use turbo_engine::{
    Solver,
    models::input::{Input, MatrixSet, Coordinates},
    models::output::Output,
    routing::{RoutingService, DbRoutingProvider, VrpRoutingIntegration, types::Location},
    ml::MlContext,
    db::{DbPool, establish_connection_pool},
};

struct AppState {
    start_time: SystemTime,
    routing_service: Option<Arc<RoutingService>>,
    vrp_integration: Option<Arc<VrpRoutingIntegration>>,
    db_pool: Option<DbPool>,
}

#[derive(Debug, Deserialize)]
struct OptimizeRequest {
    input: Input,
    algorithm: Algorithm,
    #[serde(default)]
    #[allow(dead_code)]
    params: Option<AlgorithmParams>,
    #[serde(default)]
    use_routing: bool,
    #[serde(default)]
    use_ml: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Algorithm {
    NearestNeighbor,
    BestInsertionCheapest,
    BestInsertionRegret,
    SavingsAlgorithm,
    SweepAlgorithm,
    SolomonI1,
    LocalSearch,
    Alns,
    Hgs,
    SimulatedAnnealing,
    TabuSearch,
    Adaptive,
}

impl Algorithm {
    fn to_string(&self) -> &'static str {
        match self {
            Algorithm::NearestNeighbor => "NearestNeighbor",
            Algorithm::BestInsertionCheapest => "BestInsertionCheapest",
            Algorithm::BestInsertionRegret => "BestInsertionRegret",
            Algorithm::SavingsAlgorithm => "SavingsAlgorithm",
            Algorithm::SweepAlgorithm => "SweepAlgorithm",
            Algorithm::SolomonI1 => "SolomonI1",
            Algorithm::LocalSearch => "LocalSearch",
            Algorithm::Alns => "ALNS",
            Algorithm::Hgs => "HGS",
            Algorithm::SimulatedAnnealing => "SimulatedAnnealing",
            Algorithm::TabuSearch => "TabuSearch",
            Algorithm::Adaptive => "Adaptive",
        }
    }
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct AlgorithmParams {
    sa_initial_temp: Option<f64>,
    sa_cooling_rate: Option<f64>,
    sa_min_temp: Option<f64>,
    sa_iterations_per_temp: Option<usize>,
    
    ts_tabu_tenure: Option<usize>,
    ts_max_iterations: Option<usize>,
    ts_aspiration_enabled: Option<bool>,
    
    vns_max_iterations: Option<usize>,
    vns_neighborhoods: Option<usize>,
    vns_local_search_iterations: Option<usize>,
    
    time_limit_seconds: Option<u64>,
}

#[derive(Debug, Serialize)]
struct OptimizeResponse {
    output: Output,
    metadata: OptimizationMetadata,
}

#[derive(Debug, Serialize, Clone)]
struct SuggestedDepot {
    vehicle_id: u64,
    start: Coordinates,
    end: Coordinates,
    reason: String,
}

#[derive(Debug, Serialize)]
struct OptimizationMetadata {
    algorithm_used: String,
    computation_time_seconds: f64,
    total_routes: usize,
    total_jobs_assigned: usize,
    total_jobs_unassigned: usize,
    total_cost: u64,
    total_distance: u64,
    total_duration: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    suggested_depots: Vec<SuggestedDepot>,
}

#[derive(Debug, Serialize)]
struct AlgorithmInfo {
    id: String,
    name: String,
    description: String,
    r#type: String,
}

#[derive(Debug, Serialize)]
struct AlgorithmsResponse {
    algorithms: Vec<AlgorithmInfo>,
}

#[derive(Debug, Serialize)]
struct ValidateResponse {
    is_valid: bool,
    errors: Vec<String>,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    version: String,
    uptime_seconds: u64,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

#[derive(Debug, Serialize)]
struct RoutingStatsResponse {
    is_available: bool,
}

async fn health_check(state: web::Data<Arc<AppState>>) -> impl Responder {
    let uptime = SystemTime::now()
        .duration_since(state.start_time)
        .unwrap_or_default()
        .as_secs();
    
    HttpResponse::Ok().json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: uptime,
    })
}

async fn get_algorithms() -> impl Responder {
    let algorithms = vec![
        AlgorithmInfo {
            id: "NEAREST_NEIGHBOR".to_string(),
            name: "Nearest Neighbor".to_string(),
            description: "Greedy construction heuristic that adds nearest unassigned job".to_string(),
            r#type: "CONSTRUCTION_HEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "BEST_INSERTION_CHEAPEST".to_string(),
            name: "Best Insertion (Cheapest)".to_string(),
            description: "Inserts jobs at positions with minimum cost increase".to_string(),
            r#type: "CONSTRUCTION_HEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "BEST_INSERTION_REGRET".to_string(),
            name: "Best Insertion (Regret)".to_string(),
            description: "Prioritizes jobs that are hardest to insert later".to_string(),
            r#type: "CONSTRUCTION_HEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "SAVINGS_ALGORITHM".to_string(),
            name: "Clarke-Wright Savings".to_string(),
            description: "Merges routes based on distance savings".to_string(),
            r#type: "CONSTRUCTION_HEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "SWEEP_ALGORITHM".to_string(),
            name: "Sweep Algorithm".to_string(),
            description: "Polar angle-based clustering for geographic route construction".to_string(),
            r#type: "CONSTRUCTION_HEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "SOLOMON_I1".to_string(),
            name: "Solomon I1".to_string(),
            description: "Time-window aware insertion with benchmark-grade multi-criteria evaluation".to_string(),
            r#type: "CONSTRUCTION_HEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "LOCAL_SEARCH".to_string(),
            name: "Local Search".to_string(),
            description: "Iterative improvement with 8 operators (2-opt, relocate, exchange, or-opt, cross-exchange, ejection chains). Auto-enables granular search for >100 jobs.".to_string(),
            r#type: "LOCAL_SEARCH".to_string(),
        },
        AlgorithmInfo {
            id: "ALNS".to_string(),
            name: "Adaptive Large Neighborhood Search".to_string(),
            description: "Advanced metaheuristic with 7 destroy + 6 repair operators including noise, cluster, and time-window insertion. Best for medium-large problems.".to_string(),
            r#type: "METAHEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "HGS".to_string(),
            name: "Hybrid Genetic Search".to_string(),
            description: "State-of-art genetic algorithm with solution pool and diversity management. Starts with 5 parallel construction heuristics. Best quality for large problems.".to_string(),
            r#type: "METAHEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "SIMULATED_ANNEALING".to_string(),
            name: "Simulated Annealing (Enhanced)".to_string(),
            description: "Probabilistic metaheuristic with adaptive temperature control and reheating mechanism for escaping local optima".to_string(),
            r#type: "METAHEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "TABU_SEARCH".to_string(),
            name: "Tabu Search (Enhanced)".to_string(),
            description: "Memory-based search with aspiration criteria and strategic oscillation between intensification and diversification".to_string(),
            r#type: "METAHEURISTIC".to_string(),
        },
        AlgorithmInfo {
            id: "ADAPTIVE".to_string(),
            name: "Adaptive (Recommended)".to_string(),
            description: "Automatically selects best algorithm based on problem size. Uses 5-way parallel construction then HGS for large (>200 jobs), ALNS for small (<50), hybrid for medium problems.".to_string(),
            r#type: "HYBRID".to_string(),
        },
    ];
    
    HttpResponse::Ok().json(AlgorithmsResponse { algorithms })
}

fn suggest_depot_location(jobs: &[turbo_engine::models::input::Job]) -> Coordinates {
    let job_locations: Vec<_> = jobs.iter()
        .filter_map(|j| j.location)
        .collect();
    
    if job_locations.is_empty() {
        return Coordinates(0.0, 0.0);
    }
    
    let total_lon: f64 = job_locations.iter().map(|c| c.0).sum();
    let total_lat: f64 = job_locations.iter().map(|c| c.1).sum();
    let count = job_locations.len() as f64;
    
    Coordinates(total_lon / count, total_lat / count)
}

async fn validate_routes(request: web::Json<Input>) -> impl Responder {
    match request.validate() {
        Ok(_) => HttpResponse::Ok().json(ValidateResponse {
            is_valid: true,
            errors: vec![],
            warnings: vec![],
        }),
        Err(e) => HttpResponse::Ok().json(ValidateResponse {
            is_valid: false,
            errors: vec![e.to_string()],
            warnings: vec![],
        }),
    }
}

async fn optimize_routes(
    data: web::Data<Arc<AppState>>,
    request: web::Json<OptimizeRequest>,
) -> impl Responder {
    let start = Instant::now();
    
    let mut input = request.input.clone();
    
    let mut suggested_depots: Vec<SuggestedDepot> = Vec::new();
    
    for vehicle in &mut input.vehicles {
        if vehicle.start.is_none() && vehicle.end.is_none() {
            let depot = suggest_depot_location(&input.jobs);
            vehicle.start = Some(depot);
            vehicle.end = Some(depot);
            let reason = "Both start and end calculated as centroid of all job locations".to_string();
            
            suggested_depots.push(SuggestedDepot {
                vehicle_id: vehicle.id,
                start: depot,
                end: depot,
                reason,
            });
        } else if vehicle.start.is_none() {
            let end = vehicle.end.unwrap();
            vehicle.start = Some(end);
            let reason = "Start location copied from specified end location".to_string();
            
            suggested_depots.push(SuggestedDepot {
                vehicle_id: vehicle.id,
                start: end,
                end,
                reason,
            });
        } else if vehicle.end.is_none() {
            let start = vehicle.start.unwrap();
            vehicle.end = Some(start);
            let reason = "End location copied from specified start location".to_string();
            
            suggested_depots.push(SuggestedDepot {
                vehicle_id: vehicle.id,
                start,
                end: start,
                reason,
            });
        }
    }
    
    if request.use_routing {
        if let Some(ref vrp_integration) = data.vrp_integration {
            let mut job_locations = Vec::new();
            let mut depot_locations = Vec::new();
            
            for job in &input.jobs {
                if let Some(ref location) = job.location {
                    job_locations.push(Location {
                        lon: location.0,
                        lat: location.1,
                    });
                }
            }
            
            for vehicle in &input.vehicles {
                if let Some(ref start_location) = vehicle.start {
                    depot_locations.push(Location {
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
                        if request.use_ml {
                            if let Some(ref pool) = data.db_pool {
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
                        
                        let matrix_set = MatrixSet {
                            durations,
                            distances: Some(distances),
                            costs: None,
                        };
                        
                        let mut matrices_map = HashMap::new();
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
                        return HttpResponse::InternalServerError().json(ErrorResponse {
                            error: "RoutingError".to_string(),
                            message: format!("Failed to compute routing matrix: {}", e),
                        });
                    }
                }
            }
        } else {
            return HttpResponse::BadRequest().json(ErrorResponse {
                error: "RoutingNotAvailable".to_string(),
                message: "Routing service not initialized".to_string(),
            });
        }
    }
    
    let solver = match Solver::new(input) {
        Ok(s) => s,
        Err(e) => {
            return HttpResponse::BadRequest().json(ErrorResponse {
                error: "InvalidInput".to_string(),
                message: e.to_string(),
            });
        }
    };
    
    let result = match request.algorithm {
        Algorithm::NearestNeighbor => solver.solve_nearest_neighbor(),
        Algorithm::BestInsertionCheapest => solver.solve_best_insertion_cheapest(),
        Algorithm::BestInsertionRegret => solver.solve_best_insertion_regret(),
        Algorithm::SavingsAlgorithm => solver.solve_savings(),
        Algorithm::SweepAlgorithm => solver.solve_sweep(),
        Algorithm::SolomonI1 => solver.solve_solomon_i1(),
        Algorithm::LocalSearch => solver.solve_with_local_search(),
        Algorithm::Alns => solver.solve_with_optimization(),
        Algorithm::Hgs => solver.solve_with_hgs(),
        Algorithm::SimulatedAnnealing => solver.solve_with_simulated_annealing(),
        Algorithm::TabuSearch => solver.solve_with_tabu_search(),
        Algorithm::Adaptive => solver.solve_adaptive(),
    };
    
    let mut output = match result {
        Ok(o) => o,
        Err(e) => {
            return HttpResponse::InternalServerError().json(ErrorResponse {
                error: "OptimizationFailed".to_string(),
                message: e.to_string(),
            });
        }
    };
    
    if request.use_routing {
        if let Some(ref routing_service) = data.routing_service {
            for route in &mut output.routes {
                let vehicle = request.input.vehicles.iter()
                    .find(|v| v.id == route.vehicle)
                    .unwrap();
                
                let mut prev_location: Option<Location> = vehicle.start.map(|s| Location {
                    lon: s.0,
                    lat: s.1,
                });
                
                for step in &mut route.steps {
                    if let Some(ref loc) = step.location {
                        let current_location = Location {
                            lon: loc.0,
                            lat: loc.1,
                        };
                        
                        if let Some(prev_loc) = prev_location {
                            match routing_service.route(prev_loc, current_location, "car").await {
                                Ok(route_result) => {
                                    if let Some(geometry) = route_result.geometry {
                                        step.geometry = Some(
                                            geometry.iter()
                                                .map(|(lon, lat)| Coordinates(*lon, *lat))
                                                .collect()
                                        );
                                    }
                                }
                                Err(_) => {}
                            }
                        }
                        
                        prev_location = Some(current_location);
                    }
                }
            }
        }
    }
    
    let computation_time = start.elapsed().as_secs_f64();
    
    let total_routes = output.routes.len();
    let total_jobs_assigned = output.routes.iter()
        .map(|r| r.steps.iter().filter(|s| s.job.is_some()).count())
        .sum();
    let total_jobs_unassigned = output.unassigned.len();
    let total_distance = output.summary.distance.unwrap_or(0);
    let total_duration = output.summary.duration;
    let total_cost = output.summary.cost;
    
    let metadata = OptimizationMetadata {
        algorithm_used: request.algorithm.to_string().to_string(),
        computation_time_seconds: computation_time,
        total_routes,
        total_jobs_assigned,
        total_jobs_unassigned,
        total_cost,
        total_distance,
        total_duration,
        suggested_depots,
    };
    
    HttpResponse::Ok().json(OptimizeResponse { output, metadata })
}

async fn routing_health(state: web::Data<Arc<AppState>>) -> impl Responder {
    match &state.routing_service {
        Some(_) => HttpResponse::Ok().json(serde_json::json!({
            "status": "available",
            "backend": "CH or Builtin"
        })),
        None => HttpResponse::ServiceUnavailable().json(serde_json::json!({
            "status": "unavailable",
            "message": "Routing service not initialized"
        }))
    }
}

#[derive(Debug, Deserialize)]
struct RouteRequest {
    from: LocationDto,
    to: LocationDto,
    #[serde(default = "default_profile")]
    profile: String,
}

#[derive(Debug, Deserialize)]
struct LocationDto {
    lon: f64,
    lat: f64,
}

fn default_profile() -> String {
    "car".to_string()
}

async fn compute_route(
    state: web::Data<Arc<AppState>>,
    request: web::Json<RouteRequest>,
) -> impl Responder {
    let routing_service = match &state.routing_service {
        Some(svc) => svc,
        None => return HttpResponse::ServiceUnavailable().json(ErrorResponse {
            error: "RoutingUnavailable".to_string(),
            message: "Routing service not initialized".to_string(),
        })
    };

    let from = turbo_engine::routing::types::Location {
        lon: request.from.lon,
        lat: request.from.lat,
    };
    let to = turbo_engine::routing::types::Location {
        lon: request.to.lon,
        lat: request.to.lat,
    };

    match routing_service.route(from, to, &request.profile).await {
        Ok(route) => HttpResponse::Ok().json(route),
        Err(e) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: "RoutingError".to_string(),
            message: e.to_string(),
        })
    }
}

#[derive(Debug, Deserialize)]
struct MatrixRequest {
    locations: Vec<LocationDto>,
    #[serde(default = "default_profile")]
    profile: String,
}

async fn compute_matrix(
    state: web::Data<Arc<AppState>>,
    request: web::Json<MatrixRequest>,
) -> impl Responder {
    let routing_service = match &state.routing_service {
        Some(svc) => svc,
        None => return HttpResponse::ServiceUnavailable().json(ErrorResponse {
            error: "RoutingUnavailable".to_string(),
            message: "Routing service not initialized".to_string(),
        })
    };

    let locations: Vec<_> = request.locations.iter()
        .map(|loc| turbo_engine::routing::types::Location {
            lon: loc.lon,
            lat: loc.lat,
        })
        .collect();

    match routing_service.matrix(&locations, &request.profile).await {
        Ok(matrix) => HttpResponse::Ok().json(matrix),
        Err(e) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: "RoutingError".to_string(),
            message: e.to_string(),
        })
    }
}

async fn routing_stats(state: web::Data<Arc<AppState>>) -> impl Responder {
    let is_available = state.routing_service.is_some();
    let response = RoutingStatsResponse {
        is_available,
    };
    
    HttpResponse::Ok().json(response)
}

async fn reverse_geocode(
    state: web::Data<Arc<AppState>>,
    request: web::Json<LocationDto>,
) -> impl Responder {
    let routing_service = match &state.routing_service {
        Some(svc) => svc,
        None => return HttpResponse::ServiceUnavailable().json(ErrorResponse {
            error: "RoutingUnavailable".to_string(),
            message: "Routing service not initialized".to_string(),
        })
    };

    let location = turbo_engine::routing::types::Location {
        lon: request.lon,
        lat: request.lat,
    };

    match routing_service.reverse_geocode(location).await {
        Ok(result) => HttpResponse::Ok().json(result),
        Err(e) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: "ReverseGeocodeError".to_string(),
            message: e.to_string(),
        })
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    
    // Set RUST_LOG before any threads are spawned (safe here)
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }
    env_logger::init();
    
    let pool = establish_connection_pool();
    
    let db_provider = Arc::new(DbRoutingProvider::new(pool.clone()));
    let routing_service = Arc::new(RoutingService::new(db_provider.clone()));
    let vrp_integration = Arc::new(VrpRoutingIntegration::new(routing_service.clone()));
    
    println!("🗺️  Database-backed routing initialized");
    
    let state = Arc::new(AppState {
        start_time: SystemTime::now(),
        routing_service: Some(routing_service),
        vrp_integration: Some(vrp_integration),
        db_pool: Some(pool),
    });
    
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_address = format!("0.0.0.0:{}", port);
    
    println!("🚀 TurboTrack REST API starting on http://{}", bind_address);
    println!("📚 API Documentation:");
    println!("   VRP Optimization:");
    println!("   - GET  /health              - Health check");
    println!("   - GET  /api/v1/algorithms   - List available algorithms");
    println!("   - POST /api/v1/validate     - Validate input");
    println!("   - POST /api/v1/optimize     - Optimize routes (use_routing: true/false, use_ml: true/false)");
    println!("   Routing:");
    println!("   - GET  /api/v1/routing/health        - Routing service status");
    println!("   - POST /api/v1/routing/route         - Compute single route");
    println!("   - POST /api/v1/routing/matrix        - Compute distance/duration matrix");
    println!("   - POST /api/v1/routing/reverse       - Reverse geocode (snap to road)");
    println!("   - GET  /api/v1/routing/stats         - Routing statistics");
    
    HttpServer::new(move || {
        let cors = Cors::permissive();
        
        App::new()
            .app_data(web::Data::new(state.clone()))
            .wrap(cors)
            .route("/health", web::get().to(health_check))
            .route("/api/v1/algorithms", web::get().to(get_algorithms))
            .route("/api/v1/validate", web::post().to(validate_routes))
            .route("/api/v1/optimize", web::post().to(optimize_routes))
            .route("/api/v1/routing/health", web::get().to(routing_health))
            .route("/api/v1/routing/route", web::post().to(compute_route))
            .route("/api/v1/routing/matrix", web::post().to(compute_matrix))
            .route("/api/v1/routing/reverse", web::post().to(reverse_geocode))
            .route("/api/v1/routing/stats", web::get().to(routing_stats))
    })
    .bind(&bind_address)?
    .run()
    .await
}
