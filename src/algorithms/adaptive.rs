use crate::models::input::Input;

#[derive(Debug, Clone)]
pub struct ProblemFeatures {
    pub num_jobs: usize,
    pub num_vehicles: usize,
    pub has_time_windows: bool,
    pub has_capacity: bool,
    pub has_skills: bool,
    pub geographic_spread: f64,
    pub time_window_tightness: f64,
    pub avg_job_duration: f64,
}

impl ProblemFeatures {
    pub fn extract(input: &Input) -> Self {
        let num_jobs = input.jobs.len();
        let num_vehicles = input.vehicles.len();
        
        let has_time_windows = input.jobs.iter().any(|j| !j.time_windows.is_empty());
        let has_capacity = input.jobs.iter().any(|j| {
            j.delivery.as_ref().map_or(false, |d| !d.is_empty()) ||
            j.pickup.as_ref().map_or(false, |p| !p.is_empty())
        });
        let has_skills = input.jobs.iter().any(|j| !j.skills.is_empty());
        
        let geographic_spread = Self::compute_geographic_spread(input);
        let time_window_tightness = Self::compute_time_window_tightness(input);
        let avg_job_duration = Self::compute_avg_duration(input);
        
        Self {
            num_jobs,
            num_vehicles,
            has_time_windows,
            has_capacity,
            has_skills,
            geographic_spread,
            time_window_tightness,
            avg_job_duration,
        }
    }

    fn compute_geographic_spread(input: &Input) -> f64 {
        if input.jobs.len() < 2 {
            return 0.0;
        }

        let coords: Vec<_> = input.jobs.iter().filter_map(|j| j.location).collect();
        if coords.len() < 2 {
            return 0.0;
        }

        let min_lat = coords.iter().map(|c| c.0).fold(f64::MAX, f64::min);
        let max_lat = coords.iter().map(|c| c.0).fold(f64::MIN, f64::max);
        let min_lon = coords.iter().map(|c| c.1).fold(f64::MAX, f64::min);
        let max_lon = coords.iter().map(|c| c.1).fold(f64::MIN, f64::max);

        ((max_lat - min_lat).powi(2) + (max_lon - min_lon).powi(2)).sqrt()
    }

    fn compute_time_window_tightness(input: &Input) -> f64 {
        let jobs_with_tw: Vec<_> = input.jobs.iter()
            .filter(|j| !j.time_windows.is_empty())
            .collect();

        if jobs_with_tw.is_empty() {
            return 0.0;
        }

        let total_slack: u64 = jobs_with_tw.iter()
            .flat_map(|j| &j.time_windows)
            .map(|tw| tw.1 - tw.0)
            .sum();

        let avg_slack = total_slack as f64 / jobs_with_tw.len() as f64;
        
        1.0 / (1.0 + avg_slack / 3600.0)
    }

    fn compute_avg_duration(input: &Input) -> f64 {
        if input.jobs.is_empty() {
            return 0.0;
        }

        let total_duration: u64 = input.jobs.iter()
            .map(|j| j.service)
            .sum();

        total_duration as f64 / input.jobs.len() as f64
    }
}

#[derive(Debug, Clone)]
pub struct AdaptiveParameters {
    pub alns_destroy_percentage: f64,
    pub alns_iterations: usize,
    pub local_search_intensity: usize,
    pub construction_threads: usize,
    pub use_granular_search: bool,
    pub granular_beta: f64,
}

impl Default for AdaptiveParameters {
    fn default() -> Self {
        Self {
            alns_destroy_percentage: 0.3,
            alns_iterations: 1000,
            local_search_intensity: 5,
            construction_threads: 4,
            use_granular_search: true,
            granular_beta: 1.5,
        }
    }
}

pub struct ParameterTuner;

impl ParameterTuner {
    pub fn tune(features: &ProblemFeatures) -> AdaptiveParameters {
        let mut params = AdaptiveParameters::default();

        if features.num_jobs < 50 {
            params.alns_iterations = 500;
            params.local_search_intensity = 10;
            params.use_granular_search = false;
        } else if features.num_jobs < 200 {
            params.alns_iterations = 1000;
            params.local_search_intensity = 5;
            params.use_granular_search = true;
            params.granular_beta = 1.5;
        } else {
            params.alns_iterations = 2000;
            params.local_search_intensity = 3;
            params.use_granular_search = true;
            params.granular_beta = 2.0;
        }

        if features.has_time_windows && features.time_window_tightness > 0.7 {
            params.alns_destroy_percentage = 0.2;
        } else {
            params.alns_destroy_percentage = 0.3;
        }

        if features.geographic_spread < 1.0 {
            params.granular_beta = 1.2;
        } else if features.geographic_spread > 5.0 {
            params.granular_beta = 2.5;
        }

        let num_cores = num_cpus::get();
        params.construction_threads = if features.num_jobs > 100 {
            num_cores.min(8)
        } else {
            num_cores.min(4)
        };

        params
    }

    pub fn tune_from_input(input: &Input) -> AdaptiveParameters {
        let features = ProblemFeatures::extract(input);
        Self::tune(&features)
    }
}
