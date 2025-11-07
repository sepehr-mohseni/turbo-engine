use crate::models::solution::{Solution, RouteState};
use crate::models::input::{Input, VehicleCosts};
use crate::utils::cost;

pub fn evaluate_solution(solution: &Solution, input: &Input) -> u64 {
    solution.routes.iter().map(|route| {
        let vehicle = input.vehicles.iter().find(|v| v.id == route.vehicle_id).unwrap();
        evaluate_route(route, &vehicle.costs, !route.is_empty())
    }).sum()
}

pub fn evaluate_route(route: &RouteState, costs: &VehicleCosts, is_used: bool) -> u64 {
    cost::calculate_route_cost(route.duration, route.distance, costs, is_used)
}

pub fn calculate_move_delta(
    old_duration: u64,
    new_duration: u64,
    old_distance: u64,
    new_distance: u64,
    costs: &VehicleCosts,
) -> i64 {
    cost::calculate_cost_delta(old_duration, new_duration, old_distance, new_distance, costs)
}
