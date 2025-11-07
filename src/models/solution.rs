use super::{input::StepType, Amount, JobId, VehicleId};

#[derive(Debug, Clone)]
pub struct Solution {
    pub routes: Vec<RouteState>,
    pub unassigned: Vec<UnassignedJob>,
    pub cost: u64,
}

#[derive(Debug, Clone)]
pub struct RouteState {
    pub vehicle_id: VehicleId,
    pub steps: Vec<RouteStep>,
    pub cost: u64,
    pub duration: u64,
    pub distance: u64,
    pub setup_time: u64,
    pub service_time: u64,
    pub waiting_time: u64,
    pub priority: u64,
    pub load_at_steps: Vec<Amount>,
}

#[derive(Debug, Clone)]
pub struct RouteStep {
    pub step_type: StepType,
    pub job_id: Option<JobId>,
    pub location_index: Option<usize>,
    pub arrival_time: u64,
    pub service_start: u64,
    pub service_end: u64,
    pub setup_time: u64,
    pub service_time: u64,
    pub waiting_time: u64,
    pub load_before: Amount,
    pub load_after: Amount,
    pub distance_from_prev: u64,
    pub duration_from_prev: u64,
}

#[derive(Debug, Clone)]
pub struct UnassignedJob {
    pub job_id: JobId,
    pub reason: UnassignedReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnassignedReason {
    NoVehicleWithSkills,
    CapacityExceeded,
    TimeWindowInfeasible,
    MaxTasksExceeded,
    NoFeasiblePosition,
}

impl Solution {
    pub fn empty() -> Self {
        Self {
            routes: Vec::new(),
            unassigned: Vec::new(),
            cost: 0,
        }
    }

    pub fn calculate_total_cost(&mut self) {
        self.cost = self.routes.iter().map(|r| r.cost).sum();
    }

    pub fn assigned_count(&self) -> usize {
        self.routes
            .iter()
            .map(|r| {
                r.steps
                    .iter()
                    .filter(|s| matches!(s.step_type, StepType::Job | StepType::Pickup | StepType::Delivery))
                    .count()
            })
            .sum()
    }

    pub fn total_priority(&self) -> u64 {
        self.routes.iter().map(|r| r.priority).sum()
    }
}

impl RouteState {
    pub fn new(vehicle_id: VehicleId) -> Self {
        Self {
            vehicle_id,
            steps: Vec::new(),
            cost: 0,
            duration: 0,
            distance: 0,
            setup_time: 0,
            service_time: 0,
            waiting_time: 0,
            priority: 0,
            load_at_steps: Vec::new(),
        }
    }

    pub fn recalculate_totals(&mut self, vehicle_costs: &crate::models::input::VehicleCosts) {
        self.duration = self.steps.iter().map(|s| s.duration_from_prev).sum();
        self.distance = self.steps.iter().map(|s| s.distance_from_prev).sum();
        self.setup_time = self.steps.iter().map(|s| s.setup_time).sum();
        self.service_time = self.steps.iter().map(|s| s.service_time).sum();
        self.waiting_time = self.steps.iter().map(|s| s.waiting_time).sum();
        
        let is_used = !self.is_empty();
        self.cost = crate::utils::cost::calculate_route_cost(
            self.duration,
            self.distance,
            vehicle_costs,
            is_used,
        );
    }

    pub fn is_empty(&self) -> bool {
        self.steps.iter().all(|s| matches!(s.step_type, StepType::Start | StepType::End))
    }

    pub fn task_count(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| matches!(s.step_type, StepType::Job | StepType::Pickup | StepType::Delivery))
            .count()
    }
}
