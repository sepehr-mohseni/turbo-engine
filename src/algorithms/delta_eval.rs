use crate::models::solution::RouteState;
use crate::utils::matrix::MatrixSet;
use crate::Result;

#[derive(Debug, Clone, Copy, Default)]
pub struct DeltaCost {
    pub distance: i64,
    pub duration: i64,
    pub cost: i64,
}

impl DeltaCost {
    pub fn zero() -> Self {
        Self {
            distance: 0,
            duration: 0,
            cost: 0,
        }
    }

    pub fn is_improvement(&self) -> bool {
        self.cost < 0
    }

    pub fn total_delta(&self) -> i64 {
        self.cost
    }
}

pub struct DeltaEvaluator;

impl DeltaEvaluator {
    pub fn evaluate_relocate(
        route: &RouteState,
        from_pos: usize,
        to_pos: usize,
        matrix: &MatrixSet,
    ) -> Result<DeltaCost> {
        if from_pos == to_pos || from_pos >= route.steps.len() || to_pos > route.steps.len() {
            return Ok(DeltaCost::zero());
        }

        let mut delta = DeltaCost::zero();

        let removed_before = if from_pos > 0 { from_pos - 1 } else { 0 };
        let removed_after = if from_pos < route.steps.len() - 1 { from_pos + 1 } else { from_pos };

        if from_pos < route.steps.len() - 1 {
            let loc_removed = route.steps[from_pos].location_index.unwrap_or(0);
            let loc_before = route.steps[removed_before].location_index.unwrap_or(0);
            let loc_after = route.steps[removed_after].location_index.unwrap_or(0);

            delta.distance -= matrix.distance(loc_before, loc_removed)? as i64;
            delta.distance -= matrix.distance(loc_removed, loc_after)? as i64;
            delta.distance += matrix.distance(loc_before, loc_after)? as i64;

            delta.duration -= matrix.duration(loc_before, loc_removed)? as i64;
            delta.duration -= matrix.duration(loc_removed, loc_after)? as i64;
            delta.duration += matrix.duration(loc_before, loc_after)? as i64;
        }

        let insert_pos = if to_pos > from_pos { to_pos - 1 } else { to_pos };
        if insert_pos > 0 && insert_pos < route.steps.len() {
            let loc_job = route.steps[from_pos].location_index.unwrap_or(0);
            let loc_before = route.steps[insert_pos - 1].location_index.unwrap_or(0);
            let loc_after = route.steps[insert_pos].location_index.unwrap_or(0);

            delta.distance -= matrix.distance(loc_before, loc_after)? as i64;
            delta.distance += matrix.distance(loc_before, loc_job)? as i64;
            delta.distance += matrix.distance(loc_job, loc_after)? as i64;

            delta.duration -= matrix.duration(loc_before, loc_after)? as i64;
            delta.duration += matrix.duration(loc_before, loc_job)? as i64;
            delta.duration += matrix.duration(loc_job, loc_after)? as i64;
        }

        delta.cost = delta.distance + delta.duration;

        Ok(delta)
    }

    pub fn evaluate_exchange_intra(
        route: &RouteState,
        pos1: usize,
        pos2: usize,
        matrix: &MatrixSet,
    ) -> Result<DeltaCost> {
        if pos1 == pos2 || pos1 >= route.steps.len() || pos2 >= route.steps.len() {
            return Ok(DeltaCost::zero());
        }

        let mut delta = DeltaCost::zero();

        let loc1 = route.steps[pos1].location_index.unwrap_or(0);
        let loc2 = route.steps[pos2].location_index.unwrap_or(0);

        if pos1 + 1 == pos2 {
            let loc_before1 = if pos1 > 0 {
                route.steps[pos1 - 1].location_index.unwrap_or(0)
            } else {
                loc1
            };
            let loc_after2 = if pos2 < route.steps.len() - 1 {
                route.steps[pos2 + 1].location_index.unwrap_or(0)
            } else {
                loc2
            };

            delta.distance -= matrix.distance(loc_before1, loc1)? as i64;
            delta.distance -= matrix.distance(loc1, loc2)? as i64;
            delta.distance -= matrix.distance(loc2, loc_after2)? as i64;

            delta.distance += matrix.distance(loc_before1, loc2)? as i64;
            delta.distance += matrix.distance(loc2, loc1)? as i64;
            delta.distance += matrix.distance(loc1, loc_after2)? as i64;

            delta.duration -= matrix.duration(loc_before1, loc1)? as i64;
            delta.duration -= matrix.duration(loc1, loc2)? as i64;
            delta.duration -= matrix.duration(loc2, loc_after2)? as i64;

            delta.duration += matrix.duration(loc_before1, loc2)? as i64;
            delta.duration += matrix.duration(loc2, loc1)? as i64;
            delta.duration += matrix.duration(loc1, loc_after2)? as i64;
        } else {
            let loc_before1 = if pos1 > 0 {
                route.steps[pos1 - 1].location_index.unwrap_or(0)
            } else {
                loc1
            };
            let loc_after1 = if pos1 < route.steps.len() - 1 {
                route.steps[pos1 + 1].location_index.unwrap_or(0)
            } else {
                loc1
            };

            let loc_before2 = if pos2 > 0 {
                route.steps[pos2 - 1].location_index.unwrap_or(0)
            } else {
                loc2
            };
            let loc_after2 = if pos2 < route.steps.len() - 1 {
                route.steps[pos2 + 1].location_index.unwrap_or(0)
            } else {
                loc2
            };

            delta.distance -= matrix.distance(loc_before1, loc1)? as i64;
            delta.distance -= matrix.distance(loc1, loc_after1)? as i64;
            delta.distance += matrix.distance(loc_before1, loc2)? as i64;
            delta.distance += matrix.distance(loc2, loc_after1)? as i64;

            delta.distance -= matrix.distance(loc_before2, loc2)? as i64;
            delta.distance -= matrix.distance(loc2, loc_after2)? as i64;
            delta.distance += matrix.distance(loc_before2, loc1)? as i64;
            delta.distance += matrix.distance(loc1, loc_after2)? as i64;

            delta.duration -= matrix.duration(loc_before1, loc1)? as i64;
            delta.duration -= matrix.duration(loc1, loc_after1)? as i64;
            delta.duration += matrix.duration(loc_before1, loc2)? as i64;
            delta.duration += matrix.duration(loc2, loc_after1)? as i64;

            delta.duration -= matrix.duration(loc_before2, loc2)? as i64;
            delta.duration -= matrix.duration(loc2, loc_after2)? as i64;
            delta.duration += matrix.duration(loc_before2, loc1)? as i64;
            delta.duration += matrix.duration(loc1, loc_after2)? as i64;
        }

        delta.cost = delta.distance + delta.duration;

        Ok(delta)
    }

    pub fn evaluate_two_opt(
        route: &RouteState,
        i: usize,
        j: usize,
        matrix: &MatrixSet,
    ) -> Result<DeltaCost> {
        if i >= j || i >= route.steps.len() || j >= route.steps.len() {
            return Ok(DeltaCost::zero());
        }

        let mut delta = DeltaCost::zero();

        let loc_i = route.steps[i].location_index.unwrap_or(0);
        let loc_i_next = if i + 1 < route.steps.len() {
            route.steps[i + 1].location_index.unwrap_or(0)
        } else {
            loc_i
        };

        let loc_j = route.steps[j].location_index.unwrap_or(0);
        let loc_j_next = if j + 1 < route.steps.len() {
            route.steps[j + 1].location_index.unwrap_or(0)
        } else {
            loc_j
        };

        delta.distance -= matrix.distance(loc_i, loc_i_next)? as i64;
        delta.distance -= matrix.distance(loc_j, loc_j_next)? as i64;

        delta.distance += matrix.distance(loc_i, loc_j)? as i64;
        delta.distance += matrix.distance(loc_i_next, loc_j_next)? as i64;

        delta.duration -= matrix.duration(loc_i, loc_i_next)? as i64;
        delta.duration -= matrix.duration(loc_j, loc_j_next)? as i64;

        delta.duration += matrix.duration(loc_i, loc_j)? as i64;
        delta.duration += matrix.duration(loc_i_next, loc_j_next)? as i64;

        delta.cost = delta.distance + delta.duration;

        Ok(delta)
    }

    pub fn evaluate_exchange_inter(
        route1: &RouteState,
        pos1: usize,
        route2: &RouteState,
        pos2: usize,
        matrix1: &MatrixSet,
        matrix2: &MatrixSet,
    ) -> Result<DeltaCost> {
        if pos1 >= route1.steps.len() || pos2 >= route2.steps.len() {
            return Ok(DeltaCost::zero());
        }

        let mut delta = DeltaCost::zero();

        let loc1 = route1.steps[pos1].location_index.unwrap_or(0);
        let loc2 = route2.steps[pos2].location_index.unwrap_or(0);

        let loc_before1 = if pos1 > 0 {
            route1.steps[pos1 - 1].location_index.unwrap_or(0)
        } else {
            loc1
        };
        let loc_after1 = if pos1 < route1.steps.len() - 1 {
            route1.steps[pos1 + 1].location_index.unwrap_or(0)
        } else {
            loc1
        };

        let loc_before2 = if pos2 > 0 {
            route2.steps[pos2 - 1].location_index.unwrap_or(0)
        } else {
            loc2
        };
        let loc_after2 = if pos2 < route2.steps.len() - 1 {
            route2.steps[pos2 + 1].location_index.unwrap_or(0)
        } else {
            loc2
        };

        delta.distance -= matrix1.distance(loc_before1, loc1)? as i64;
        delta.distance -= matrix1.distance(loc1, loc_after1)? as i64;
        delta.distance += matrix1.distance(loc_before1, loc2)? as i64;
        delta.distance += matrix1.distance(loc2, loc_after1)? as i64;

        delta.distance -= matrix2.distance(loc_before2, loc2)? as i64;
        delta.distance -= matrix2.distance(loc2, loc_after2)? as i64;
        delta.distance += matrix2.distance(loc_before2, loc1)? as i64;
        delta.distance += matrix2.distance(loc1, loc_after2)? as i64;

        delta.duration -= matrix1.duration(loc_before1, loc1)? as i64;
        delta.duration -= matrix1.duration(loc1, loc_after1)? as i64;
        delta.duration += matrix1.duration(loc_before1, loc2)? as i64;
        delta.duration += matrix1.duration(loc2, loc_after1)? as i64;

        delta.duration -= matrix2.duration(loc_before2, loc2)? as i64;
        delta.duration -= matrix2.duration(loc2, loc_after2)? as i64;
        delta.duration += matrix2.duration(loc_before2, loc1)? as i64;
        delta.duration += matrix2.duration(loc1, loc_after2)? as i64;

        delta.cost = delta.distance + delta.duration;

        Ok(delta)
    }
}
