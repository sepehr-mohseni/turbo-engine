use crate::error::{Error, Result};

#[derive(Debug, Clone)]
pub struct Matrix {
    data: Vec<Vec<u64>>,
    size: usize,
}

impl Matrix {
    pub fn new(data: Vec<Vec<u64>>) -> Result<Self> {
        if data.is_empty() {
            return Err(Error::MatrixError("Matrix cannot be empty".to_string()));
        }

        let size = data.len();
        
        for row in &data {
            if row.len() != size {
                return Err(Error::MatrixError(format!(
                    "Matrix must be square. Expected {} columns, found {}",
                    size,
                    row.len()
                )));
            }
        }

        Ok(Self { data, size })
    }

    pub fn get(&self, from: usize, to: usize) -> Result<u64> {
        if from >= self.size || to >= self.size {
            return Err(Error::MatrixError(format!(
                "Index out of bounds: ({}, {}) for matrix of size {}",
                from, to, self.size
            )));
        }
        Ok(self.data[from][to])
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn identity(size: usize) -> Self {
        let data = (0..size)
            .map(|i| (0..size).map(|j| if i == j { 0 } else { 1 }).collect())
            .collect();
        Self { data, size }
    }

    pub fn zeros(size: usize) -> Self {
        let data = vec![vec![0; size]; size];
        Self { data, size }
    }
}

#[derive(Debug, Clone)]
pub struct MatrixSet {
    pub durations: Matrix,
    pub distances: Option<Matrix>,
    pub costs: Option<Matrix>,
}

impl MatrixSet {
    pub fn new(
        durations: Matrix,
        distances: Option<Matrix>,
        costs: Option<Matrix>,
    ) -> Result<Self> {
        let size = durations.size();

        if let Some(ref d) = distances {
            if d.size() != size {
                return Err(Error::MatrixError(format!(
                    "Distance matrix size {} doesn't match duration matrix size {}",
                    d.size(),
                    size
                )));
            }
        }

        if let Some(ref c) = costs {
            if c.size() != size {
                return Err(Error::MatrixError(format!(
                    "Cost matrix size {} doesn't match duration matrix size {}",
                    c.size(),
                    size
                )));
            }
        }

        Ok(Self {
            durations,
            distances,
            costs,
        })
    }

    pub fn duration(&self, from: usize, to: usize) -> Result<u64> {
        self.durations.get(from, to)
    }

    pub fn distance(&self, from: usize, to: usize) -> Result<u64> {
        if let Some(ref d) = self.distances {
            d.get(from, to)
        } else {
            Ok(0)
        }
    }

    pub fn cost(&self, from: usize, to: usize) -> Result<u64> {
        if let Some(ref c) = self.costs {
            c.get(from, to)
        } else {
            self.duration(from, to)
        }
    }
}

