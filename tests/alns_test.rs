use turbo_engine::algorithms::meta::alns::ALNS;
use turbo_engine::models::solution::{Solution, RouteState, RouteStep};
use turbo_engine::models::input::{Input, StepType, Vehicle, Coordinates};
use turbo_engine::utils::matrix::{Matrix, MatrixSet};
use std::collections::HashMap;

fn create_test_input() -> Input {
    Input {
        jobs: vec![],
        shipments: vec![],
        vehicles: vec![
            Vehicle {
                id: 1,
                depot_id: Some("1".to_string()),
                description: None,
                profile: "car".to_string(),
                start: Some(Coordinates(0.0, 0.0)),
                start_index: None,
                end: Some(Coordinates(0.0, 0.0)),
                end_index: None,
                capacity: Some(vec![100]),
                skills: vec![],
                time_window: None,
                breaks: vec![],
                speed_factor: 1.0,
                max_tasks: None,
                max_travel_time: None,
                max_distance: None,
                costs: turbo_engine::models::input::VehicleCosts {
                    fixed: 0,
                    per_hour: 3600,
                    per_km: 0,
                },
                r#type: None,
                steps: vec![],
            }
        ],
        matrices: None,
    }
}

fn create_test_matrices() -> HashMap<String, MatrixSet> {
    let size = 10;
    let mut data = vec![vec![0u64; size]; size];
    
    for i in 0..size {
        for j in 0..size {
            let dist = if i == j { 0 } else { ((i as i32 - j as i32).abs() * 100) as u64 };
            data[i][j] = dist;
        }
    }
    
    let matrix = Matrix::new(data).unwrap();
    let matrix_set = MatrixSet::new(matrix.clone(), Some(matrix), None).unwrap();
    
    let mut matrices = HashMap::new();
    matrices.insert("car".to_string(), matrix_set);
    matrices
}

fn create_test_solution() -> Solution {
    let mut solution = Solution::empty();
    let mut route = RouteState::new(1);
    
    for i in 0..5 {
        route.steps.push(RouteStep {
            step_type: StepType::Job,
            job_id: Some(i),
            location_index: Some(i as usize),
            arrival_time: i * 100,
            service_start: i * 100,
            service_end: i * 100 + 50,
            setup_time: 0,
            service_time: 50,
            waiting_time: 0,
            load_before: vec![0],
            load_after: vec![0],
            distance_from_prev: 100,
            duration_from_prev: 100,
        });
    }

    solution.routes.push(route);
    solution.cost = 500;
    solution
}

#[test]
fn test_alns_creation() {
    let _alns = ALNS::new(100);
}

#[test]
fn test_alns_optimize() {
    let mut alns = ALNS::new(10);
    let solution = create_test_solution();
    let input = create_test_input();
    let matrices = create_test_matrices();
    
    let result = alns.optimize(&solution, &input, &matrices);
    assert!(result.is_ok());
}
