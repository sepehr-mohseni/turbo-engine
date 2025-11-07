use turbo_engine::algorithms::delta_eval::DeltaEvaluator;
use turbo_engine::models::solution::{RouteState, RouteStep};
use turbo_engine::models::input::StepType;
use turbo_engine::utils::matrix::{Matrix, MatrixSet};

fn create_test_route() -> RouteState {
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
    
    route
}

fn create_test_matrix() -> MatrixSet {
    let size = 5;
    let mut data = vec![vec![0u64; size]; size];
    
    for i in 0..size {
        for j in 0..size {
            let dist = if i == j { 0 } else { ((i as i32 - j as i32).abs() * 100) as u64 };
            data[i][j] = dist;
        }
    }
    
    let matrix = Matrix::new(data).unwrap();
    MatrixSet::new(matrix.clone(), Some(matrix.clone()), None).unwrap()
}

#[test]
fn test_delta_relocate() {
    let route = create_test_route();
    let matrix = create_test_matrix();
    
    let delta = DeltaEvaluator::evaluate_relocate(&route, 1, 3, &matrix);
    assert!(delta.is_ok());
}

#[test]
fn test_delta_exchange_intra() {
    let route = create_test_route();
    let matrix = create_test_matrix();
    
    let delta = DeltaEvaluator::evaluate_exchange_intra(&route, 1, 3, &matrix);
    assert!(delta.is_ok());
}

#[test]
fn test_delta_two_opt() {
    let route = create_test_route();
    let matrix = create_test_matrix();
    
    let delta = DeltaEvaluator::evaluate_two_opt(&route, 1, 3, &matrix);
    assert!(delta.is_ok());
}

#[test]
fn test_delta_exchange_inter() {
    let route1 = create_test_route();
    let route2 = create_test_route();
    let matrix = create_test_matrix();
    
    let delta = DeltaEvaluator::evaluate_exchange_inter(&route1, 1, &route2, 2, &matrix, &matrix);
    assert!(delta.is_ok());
}
