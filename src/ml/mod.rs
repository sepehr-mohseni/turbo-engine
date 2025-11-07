use thiserror::Error;
use diesel::prelude::*;
use crate::db::DbPool;

#[derive(Error, Debug)]
pub enum MlError {
    #[error("Model not loaded: {0}")]
    ModelNotLoaded(String),
    
    #[error("Database error: {0}")]
    Database(String),
    
    #[error("Insufficient data: {0}")]
    InsufficientData(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type MlResult<T> = Result<T, MlError>;

pub struct MlContext {
    pub enabled: bool,
    pub pool: Option<DbPool>,
    pub traffic_baseline: Option<f32>,
    pub quality_baseline: Option<f32>,
}

impl MlContext {
    pub fn new(enabled: bool, pool: Option<DbPool>) -> Self {
        Self { 
            enabled,
            pool,
            traffic_baseline: None,
            quality_baseline: None,
        }
    }
    
    pub fn train_traffic_model(&mut self) -> MlResult<f32> {
        if !self.enabled {
            return Err(MlError::ModelNotLoaded("ML not enabled".to_string()));
        }
        
        let pool = self.pool.as_ref()
            .ok_or_else(|| MlError::Database("No database connection".to_string()))?;
        
        let mut conn = pool.get()
            .map_err(|e| MlError::Database(format!("Connection failed: {}", e)))?;
        
        use crate::db::schema::traffic_observations::dsl::*;
        
        let baseline: f32 = traffic_observations
            .select(diesel::dsl::sql::<diesel::sql_types::Float>("COALESCE(AVG(speed_kmh), 40.0)::real"))
            .first(&mut conn)
            .map_err(|e| MlError::Database(format!("Query failed: {}", e)))?;
        
        self.traffic_baseline = Some(baseline);
        Ok(baseline)
    }
    
    pub fn train_quality_model(&mut self) -> MlResult<f32> {
        if !self.enabled {
            return Err(MlError::ModelNotLoaded("ML not enabled".to_string()));
        }
        
        let pool = self.pool.as_ref()
            .ok_or_else(|| MlError::Database("No database connection".to_string()))?;
        
        let mut conn = pool.get()
            .map_err(|e| MlError::Database(format!("Connection failed: {}", e)))?;
        
        use crate::db::schema::driver_feedback::dsl::*;
        
        let baseline: f32 = driver_feedback
            .filter(rating.is_not_null())
            .select(diesel::dsl::sql::<diesel::sql_types::Float>("COALESCE(AVG(rating), 3.5)::real"))
            .first(&mut conn)
            .map_err(|e| MlError::Database(format!("Query failed: {}", e)))?;
        
        self.quality_baseline = Some(baseline);
        Ok(baseline)
    }
    
    pub fn predict_traffic(&self, _segment: &str) -> f32 {
        self.traffic_baseline.unwrap_or(40.0)
    }
    
    pub fn score_route_quality(&self, _route_features: &[f32]) -> f32 {
        self.quality_baseline.unwrap_or(3.5)
    }
}
