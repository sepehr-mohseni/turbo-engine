use crate::models::input::TimeWindow;
use crate::models::solution::RouteState;
use crate::models::Amount;

pub fn check_skills(vehicle_skills: &[u32], required_skills: &[u32]) -> bool {
    required_skills.iter().all(|s| vehicle_skills.contains(s))
}

pub fn check_capacity(current_load: &Amount, addition: &Amount, capacity: &Amount) -> bool {
    for i in 0..capacity.len() {
        let current = current_load.get(i).unwrap_or(&0);
        let add = addition.get(i).unwrap_or(&0);
        let cap = capacity[i];
        
        if current + add > cap {
            return false;
        }
    }
    true
}

pub fn check_time_windows(time: u64, windows: &[TimeWindow]) -> bool {
    if windows.is_empty() {
        return true;
    }
    windows.iter().any(|tw| tw.contains(time))
}

pub fn calculate_waiting_time(arrival: u64, windows: &[TimeWindow]) -> u64 {
    if windows.is_empty() {
        return 0;
    }

    for tw in windows {
        if arrival <= tw.end() {
            if arrival < tw.start() {
                return tw.start() - arrival;
            } else {
                return 0;
            }
        }
    }

    0
}

pub fn check_max_tasks(route: &RouteState, max_tasks: Option<usize>) -> bool {
    if let Some(max) = max_tasks {
        route.task_count() <= max
    } else {
        true
    }
}

pub fn check_max_travel_time(route: &RouteState, max_time: Option<u64>) -> bool {
    if let Some(max) = max_time {
        route.duration <= max
    } else {
        true
    }
}

pub fn check_max_distance(route: &RouteState, max_dist: Option<u64>) -> bool {
    if let Some(max) = max_dist {
        route.distance <= max
    } else {
        true
    }
}

