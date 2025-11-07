//! Integration tests for the routing engine

use turbo_engine::{io, Solver};

#[test]
fn test_simple_vrp() {
    let input_json = r#"
    {
        "vehicles": [
            {
                "id": 1,
                "start_index": 0,
                "end_index": 0,
                "capacity": [10]
            }
        ],
        "jobs": [
            {
                "id": 1,
                "location_index": 1,
                "delivery": [3],
                "service": 100
            },
            {
                "id": 2,
                "location_index": 2,
                "delivery": [2],
                "service": 100
            }
        ],
        "matrices": {
            "car": {
                "durations": [
                    [0, 100, 200],
                    [100, 0, 150],
                    [200, 150, 0]
                ],
                "distances": [
                    [0, 1000, 2000],
                    [1000, 0, 1500],
                    [2000, 1500, 0]
                ]
            }
        }
    }
    "#;

    let input = io::parse_input_str(input_json).expect("Failed to parse input");
    let solver = Solver::new(input).expect("Failed to create solver");
    let output = solver.solve().expect("Failed to solve");

    assert_eq!(output.code, 0);
    assert_eq!(output.summary.unassigned, 0, "All jobs should be assigned");
    assert_eq!(output.routes.len(), 1, "Should have one route");
    assert_eq!(output.unassigned.len(), 0);
}

#[test]
fn test_skills_constraint() {
    let input_json = r#"
    {
        "vehicles": [
            {
                "id": 1,
                "start_index": 0,
                "end_index": 0,
                "skills": [1, 2]
            }
        ],
        "jobs": [
            {
                "id": 1,
                "location_index": 1,
                "skills": [1]
            },
            {
                "id": 2,
                "location_index": 2,
                "skills": [3]
            }
        ],
        "matrices": {
            "car": {
                "durations": [
                    [0, 100, 200],
                    [100, 0, 150],
                    [200, 150, 0]
                ]
            }
        }
    }
    "#;

    let input = io::parse_input_str(input_json).expect("Failed to parse input");
    let solver = Solver::new(input).expect("Failed to create solver");
    let output = solver.solve().expect("Failed to solve");

    assert_eq!(output.code, 0);
    assert!(output.summary.unassigned >= 1, "Job without matching skills should be unassigned");
}

#[test]
fn test_capacity_constraint() {
    let input_json = r#"
    {
        "vehicles": [
            {
                "id": 1,
                "start_index": 0,
                "end_index": 0,
                "capacity": [5]
            }
        ],
        "jobs": [
            {
                "id": 1,
                "location_index": 1,
                "delivery": [3]
            },
            {
                "id": 2,
                "location_index": 2,
                "delivery": [4]
            }
        ],
        "matrices": {
            "car": {
                "durations": [
                    [0, 100, 200],
                    [100, 0, 150],
                    [200, 150, 0]
                ]
            }
        }
    }
    "#;

    let input = io::parse_input_str(input_json).expect("Failed to parse input");
    let solver = Solver::new(input).expect("Failed to create solver");
    let output = solver.solve().expect("Failed to solve");

    assert_eq!(output.code, 0);
    assert!(output.summary.unassigned >= 1, "Jobs exceeding capacity should be unassigned");
}

#[test]
fn test_multi_depot() {
    let input_json = r#"
    {
        "vehicles": [
            {
                "id": 1,
                "depot_id": "depot_north",
                "start_index": 0,
                "end_index": 0,
                "capacity": [10]
            },
            {
                "id": 2,
                "depot_id": "depot_south",
                "start_index": 1,
                "end_index": 1,
                "capacity": [10]
            }
        ],
        "jobs": [
            {
                "id": 1,
                "depot_id": "depot_north",
                "location_index": 2,
                "delivery": [3],
                "service": 100
            },
            {
                "id": 2,
                "depot_id": "depot_north",
                "location_index": 3,
                "delivery": [2],
                "service": 100
            },
            {
                "id": 3,
                "depot_id": "depot_south",
                "location_index": 4,
                "delivery": [4],
                "service": 100
            },
            {
                "id": 4,
                "depot_id": "depot_south",
                "location_index": 5,
                "delivery": [3],
                "service": 100
            }
        ],
        "matrices": {
            "car": {
                "durations": [
                    [0, 500, 100, 150, 400, 450],
                    [500, 0, 400, 450, 100, 150],
                    [100, 400, 0, 50, 500, 550],
                    [150, 450, 50, 0, 550, 600],
                    [400, 100, 500, 550, 0, 50],
                    [450, 150, 550, 600, 50, 0]
                ],
                "distances": [
                    [0, 5000, 1000, 1500, 4000, 4500],
                    [5000, 0, 4000, 4500, 1000, 1500],
                    [1000, 4000, 0, 500, 5000, 5500],
                    [1500, 4500, 500, 0, 5500, 6000],
                    [4000, 1000, 5000, 5500, 0, 500],
                    [4500, 1500, 5500, 6000, 500, 0]
                ]
            }
        }
    }
    "#;

    let input = io::parse_input_str(input_json).expect("Failed to parse input");
    let solver = Solver::new(input).expect("Failed to create solver");
    let output = solver.solve().expect("Failed to solve");

    assert_eq!(output.code, 0);
    assert_eq!(output.summary.unassigned, 0, "All jobs should be assigned");
    assert_eq!(output.routes.len(), 2, "Should have 2 routes (one per depot)");

    for route in &output.routes {
        let vehicle_id = route.vehicle;
        let depot_id = if vehicle_id == 1 { "depot_north" } else { "depot_south" };
        
        for step in &route.steps {
            if matches!(step.r#type, turbo_engine::models::input::StepType::Job) {
                if let Some(job_id) = step.id {
                    let expected_depot = if job_id <= 2 { "depot_north" } else { "depot_south" };
                    assert_eq!(depot_id, expected_depot, 
                        "Job {} from {} should not be assigned to vehicle from {}", 
                        job_id, expected_depot, depot_id);
                }
            }
        }
    }
}
