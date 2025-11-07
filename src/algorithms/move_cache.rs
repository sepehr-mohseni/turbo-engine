use crate::models::solution::Solution;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveType {
    Relocate,
    Exchange,
    TwoOpt,
}

#[derive(Debug, Clone)]
pub struct CachedMove {
    pub move_type: MoveType,
    pub route_idx: usize,
    pub position: usize,
    pub target_route_idx: Option<usize>,
    pub target_position: Option<usize>,
    pub estimated_delta: i64,
}

pub struct MoveCache {
    relocate_moves: Vec<CachedMove>,
    exchange_moves: Vec<CachedMove>,
    two_opt_moves: Vec<CachedMove>,
    max_cache_size: usize,
}

impl MoveCache {
    pub fn new(max_cache_size: usize) -> Self {
        Self {
            relocate_moves: Vec::with_capacity(max_cache_size),
            exchange_moves: Vec::with_capacity(max_cache_size),
            two_opt_moves: Vec::with_capacity(max_cache_size),
            max_cache_size,
        }
    }

    pub fn cache_relocate_move(&mut self, cached_move: CachedMove) {
        if self.relocate_moves.len() < self.max_cache_size {
            self.relocate_moves.push(cached_move);
        } else {
            let worst_idx = self.relocate_moves
                .iter()
                .enumerate()
                .max_by_key(|(_, m)| m.estimated_delta)
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            
            if cached_move.estimated_delta < self.relocate_moves[worst_idx].estimated_delta {
                self.relocate_moves[worst_idx] = cached_move;
            }
        }
        
        self.relocate_moves.sort_by_key(|m| m.estimated_delta);
    }

    pub fn cache_exchange_move(&mut self, cached_move: CachedMove) {
        if self.exchange_moves.len() < self.max_cache_size {
            self.exchange_moves.push(cached_move);
        } else {
            let worst_idx = self.exchange_moves
                .iter()
                .enumerate()
                .max_by_key(|(_, m)| m.estimated_delta)
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            
            if cached_move.estimated_delta < self.exchange_moves[worst_idx].estimated_delta {
                self.exchange_moves[worst_idx] = cached_move;
            }
        }
        
        self.exchange_moves.sort_by_key(|m| m.estimated_delta);
    }

    pub fn cache_two_opt_move(&mut self, cached_move: CachedMove) {
        if self.two_opt_moves.len() < self.max_cache_size {
            self.two_opt_moves.push(cached_move);
        } else {
            let worst_idx = self.two_opt_moves
                .iter()
                .enumerate()
                .max_by_key(|(_, m)| m.estimated_delta)
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            
            if cached_move.estimated_delta < self.two_opt_moves[worst_idx].estimated_delta {
                self.two_opt_moves[worst_idx] = cached_move;
            }
        }
        
        self.two_opt_moves.sort_by_key(|m| m.estimated_delta);
    }

    pub fn get_best_relocate_moves(&self, k: usize) -> &[CachedMove] {
        let end = k.min(self.relocate_moves.len());
        &self.relocate_moves[..end]
    }

    pub fn get_best_exchange_moves(&self, k: usize) -> &[CachedMove] {
        let end = k.min(self.exchange_moves.len());
        &self.exchange_moves[..end]
    }

    pub fn get_best_two_opt_moves(&self, k: usize) -> &[CachedMove] {
        let end = k.min(self.two_opt_moves.len());
        &self.two_opt_moves[..end]
    }

    pub fn clear(&mut self) {
        self.relocate_moves.clear();
        self.exchange_moves.clear();
        self.two_opt_moves.clear();
    }

    pub fn rebuild(&mut self, _solution: &Solution) {
        self.clear();
    }
}

pub struct MoveCacheBuilder {
    max_cache_size: usize,
}

impl MoveCacheBuilder {
    pub fn new() -> Self {
        Self {
            max_cache_size: 100,
        }
    }

    pub fn with_max_size(mut self, size: usize) -> Self {
        self.max_cache_size = size;
        self
    }

    pub fn build(self) -> MoveCache {
        MoveCache::new(self.max_cache_size)
    }
}

impl Default for MoveCacheBuilder {
    fn default() -> Self {
        Self::new()
    }
}
