use rand::Rng;

pub struct AdaptiveWeights {
    destroy_weights: Vec<f64>,
    repair_weights: Vec<f64>,
    destroy_usage: Vec<usize>,
    repair_usage: Vec<usize>,
    destroy_success: Vec<usize>,
    repair_success: Vec<usize>,
    decay_factor: f64,
}

impl AdaptiveWeights {
    pub fn new(num_destroy: usize, num_repair: usize) -> Self {
        Self {
            destroy_weights: vec![1.0; num_destroy],
            repair_weights: vec![1.0; num_repair],
            destroy_usage: vec![0; num_destroy],
            repair_usage: vec![0; num_repair],
            destroy_success: vec![0; num_destroy],
            repair_success: vec![0; num_repair],
            decay_factor: 0.95,
        }
    }

    pub fn select_destroy_operator(&self, rng: &mut dyn rand::RngCore) -> usize {
        self.select_by_weight(&self.destroy_weights, rng)
    }

    pub fn select_repair_operator(&self, rng: &mut dyn rand::RngCore) -> usize {
        self.select_by_weight(&self.repair_weights, rng)
    }

    fn select_by_weight(&self, weights: &[f64], rng: &mut dyn rand::RngCore) -> usize {
        let total: f64 = weights.iter().sum();
        if total == 0.0 {
            return rng.gen_range(0..weights.len());
        }

        let mut random_value = rng.gen_range(0.0..total);
        
        for (idx, &weight) in weights.iter().enumerate() {
            random_value -= weight;
            if random_value <= 0.0 {
                return idx;
            }
        }

        weights.len() - 1
    }

    pub fn update_operators(&mut self, destroy_idx: usize, repair_idx: usize, reward: i32) {
        if destroy_idx < self.destroy_weights.len() {
            self.destroy_usage[destroy_idx] += 1;
            if reward > 0 {
                self.destroy_success[destroy_idx] += 1;
                self.destroy_weights[destroy_idx] += reward as f64;
            }
        }

        if repair_idx < self.repair_weights.len() {
            self.repair_usage[repair_idx] += 1;
            if reward > 0 {
                self.repair_success[repair_idx] += 1;
                self.repair_weights[repair_idx] += reward as f64;
            }
        }
    }

    pub fn normalize(&mut self) {
        for weight in &mut self.destroy_weights {
            *weight *= self.decay_factor;
            if *weight < 0.1 {
                *weight = 0.1;
            }
        }

        for weight in &mut self.repair_weights {
            *weight *= self.decay_factor;
            if *weight < 0.1 {
                *weight = 0.1;
            }
        }
    }

    #[allow(dead_code)]
    pub fn get_statistics(&self) -> (Vec<f64>, Vec<f64>) {
        let destroy_success_rates: Vec<f64> = self.destroy_usage.iter()
            .zip(&self.destroy_success)
            .map(|(&usage, &success)| {
                if usage > 0 {
                    success as f64 / usage as f64
                } else {
                    0.0
                }
            })
            .collect();

        let repair_success_rates: Vec<f64> = self.repair_usage.iter()
            .zip(&self.repair_success)
            .map(|(&usage, &success)| {
                if usage > 0 {
                    success as f64 / usage as f64
                } else {
                    0.0
                }
            })
            .collect();

        (destroy_success_rates, repair_success_rates)
    }
}

