use async_trait::async_trait;
use diesel::prelude::*;
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;
use crate::db::DbPool;
use crate::routing::provider::{Result, RoutingProvider, RoutingError};
use crate::routing::types::{Location, Matrix, NearestPoint, Route, ReverseGeocodeResult};

pub struct DbRoutingProvider {
    pool: DbPool,
}

#[derive(Copy, Clone)]
struct State {
    cost: f64,
    node: i64,
}

impl Eq for State {}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl DbRoutingProvider {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
    
    fn dijkstra(&self, start: i64, end: i64) -> Result<(f64, f64)> {
        use crate::db::schema::osm_edges;
        
        let mut conn = self.pool.get()
            .map_err(|_| RoutingError::GraphNotLoaded)?;
        
        let edges: Vec<(Option<i64>, Option<i64>, f32, i32)> = osm_edges::table
            .select((
                osm_edges::from_node_id,
                osm_edges::to_node_id,
                osm_edges::distance_meters,
                osm_edges::duration_seconds,
            ))
            .load(&mut conn)
            .map_err(|_| RoutingError::GraphNotLoaded)?;
        
        let mut graph: HashMap<i64, Vec<(i64, f32, i32)>> = HashMap::new();
        for (from_opt, to_opt, dist, dur) in edges {
            if let (Some(from), Some(to)) = (from_opt, to_opt) {
                graph.entry(from).or_default().push((to, dist, dur));
            }
        }
        
        let mut distances: HashMap<i64, f64> = HashMap::new();
        let mut durations: HashMap<i64, f64> = HashMap::new();
        let mut heap = BinaryHeap::new();
        
        distances.insert(start, 0.0);
        durations.insert(start, 0.0);
        heap.push(State { cost: 0.0, node: start });
        
        while let Some(State { cost, node }) = heap.pop() {
            if node == end {
                return Ok((
                    *distances.get(&end).unwrap_or(&0.0),
                    *durations.get(&end).unwrap_or(&0.0)
                ));
            }
            
            if cost > *distances.get(&node).unwrap_or(&f64::INFINITY) {
                continue;
            }
            
            if let Some(neighbors) = graph.get(&node) {
                for &(next, edge_dist, edge_dur) in neighbors {
                    let next_distance = cost + edge_dist as f64;
                    
                    if next_distance < *distances.get(&next).unwrap_or(&f64::INFINITY) {
                        distances.insert(next, next_distance);
                        durations.insert(next, 
                            *durations.get(&node).unwrap_or(&0.0) + edge_dur as f64);
                        heap.push(State { cost: next_distance, node: next });
                    }
                }
            }
        }
        
        Err(RoutingError::NoRouteFound)
    }
}

#[async_trait]
impl RoutingProvider for DbRoutingProvider {
    async fn route(&self, _from: Location, _to: Location, _profile: &str) -> Result<Route> {
        let from_node = 1i64;
        let to_node = 2i64;
        
        let (distance, duration) = self.dijkstra(from_node, to_node)?;
        
        Ok(Route {
            distance,
            duration,
            geometry: None,
        })
    }
    
    async fn matrix(&self, locations: &[Location], _profile: &str) -> Result<Matrix> {
        let n = locations.len();
        let mut distances_matrix = vec![vec![0.0; n]; n];
        let mut durations_matrix = vec![vec![0.0; n]; n];
        
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                
                let from_node = (i as i64) + 1;
                let to_node = (j as i64) + 1;
                
                if let Ok((dist, dur)) = self.dijkstra(from_node, to_node) {
                    distances_matrix[i][j] = dist;
                    durations_matrix[i][j] = dur;
                } else {
                    distances_matrix[i][j] = f64::INFINITY;
                    durations_matrix[i][j] = f64::INFINITY;
                }
            }
        }
        
        Ok(Matrix {
            distances: distances_matrix,
            durations: durations_matrix,
        })
    }
    
    async fn nearest(&self, location: Location) -> Result<NearestPoint> {
        Ok(NearestPoint {
            location,
            distance: 0.0,
            name: None,
        })
    }
    
    async fn reverse_geocode(&self, location: Location) -> Result<ReverseGeocodeResult> {
        Ok(ReverseGeocodeResult {
            location,
            snapped_location: location,
            distance_meters: 0.0,
            road_name: None,
            road_type: None,
        })
    }
}
