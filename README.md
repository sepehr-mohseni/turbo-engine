# TurboEngine

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-orange.svg)](https://www.rust-lang.org/)

A high-performance **Vehicle Routing Problem (VRP)** optimization engine written in Rust. TurboEngine provides state-of-the-art algorithms for solving complex routing and scheduling problems with real-world constraints.

## 🚀 Features

- **12+ Optimization Algorithms**: From construction heuristics to advanced metaheuristics
  - Construction: Nearest Neighbor, Best Insertion, Savings, Sweep, Solomon I1
  - Local Search: 2-opt, Relocate, Exchange, Or-opt, Cross-exchange, Ejection Chains
  - Metaheuristics: ALNS, HGS, Simulated Annealing, Tabu Search
- **Adaptive Solving**: Automatically selects the best algorithm based on problem size
- **Real-World Routing**: Integration with OpenStreetMap and routing engines
- **High Performance**: Parallel construction, granular search, delta evaluation
- **Multiple Interfaces**: RESTful API, gRPC, and command-line interface
- **Flexible Constraints**: Time windows, capacity, skills, priorities, and more

## 📋 Prerequisites

- **Rust**: 1.89 or higher
- **PostgreSQL** (with PostGIS): For persistent routing data storage (optional)
- **Protocol Buffers Compiler**: For gRPC support

## 🔧 Installation

### From Source

```bash
# Clone the repository
git clone https://github.com/sepehr-mohseni/turbo-engine.git
cd turbo-engine

# Build the project
cargo build --release

# Run tests
cargo test
```

### Using Docker

```bash
# Build and run with Docker Compose
docker-compose up -d

# The REST API will be available at http://localhost:8090
# The gRPC API will be available at localhost:50051
```

## 🎯 Quick Start

### Command Line Interface

```bash
# Solve a VRP problem from JSON input
cat problem.json | cargo run --release

# With specific algorithm
SOLVER_MODE=alns cat problem.json | cargo run --release
```

### REST API

```bash
# Start the REST server
cargo run --release --bin turbo-rest

# Solve a problem
curl -X POST http://localhost:8090/api/v1/solve \
  -H "Content-Type: application/json" \
  -d @problem.json
```

### gRPC API

```bash
# Start the gRPC server
cargo run --release --bin turbo-grpc
```

### As a Library

Add to your `Cargo.toml`:

```toml
[dependencies]
turbo-engine = "1.0.0"
```

Example usage:

```rust
use turbo_engine::{Solver, io};
use std::io::stdin;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse input from stdin
    let input = io::parse_input(stdin())?;

    // Create solver and solve adaptively
    let solver = Solver::new(input)?;
    let output = solver.solve_adaptive()?;

    // Write output
    io::write_output(std::io::stdout(), &output)?;
    Ok(())
}
```

## 📖 Documentation

### Input Format

The engine accepts JSON input with the following structure:

```json
{
  "jobs": [
    {
      "id": "job1",
      "location": [51.5074, -0.1278],
      "duration": 300,
      "demand": [10],
      "time_windows": [[32400, 64800]],
      "priority": 10
    }
  ],
  "vehicles": [
    {
      "id": "vehicle1",
      "start_location": [51.5074, -0.1278],
      "capacity": [100],
      "time_window": [28800, 72000]
    }
  ]
}
```

### Algorithm Modes

Set the `SOLVER_MODE` environment variable:

- `adaptive` (default): Automatically selects the best algorithm
- `basic`: Fast nearest neighbor construction
- `local`: Construction + local search
- `alns`: Adaptive Large Neighborhood Search
- `hgs`: Hybrid Genetic Search

### Output Format

```json
{
  "routes": [
    {
      "vehicle_id": "vehicle1",
      "steps": [
        {
          "location": [51.5074, -0.1278],
          "arrival_time": 32400,
          "job_id": "job1"
        }
      ],
      "cost": 1234.56,
      "distance": 15000,
      "duration": 3600
    }
  ],
  "unassigned": [],
  "total_cost": 1234.56
}
```

## 🛠️ Development

### Project Structure

```
turbo-engine/
├── src/
│   ├── algorithms/       # VRP algorithms
│   ├── models/          # Data structures
│   ├── solver/          # Solver engine
│   ├── routing/         # Routing integration
│   ├── utils/           # Utilities
│   └── bin/             # Binary targets
├── tests/               # Integration tests
├── proto/               # Protocol buffers
└── migrations/          # Database migrations
```

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test alns_test

# Run with logging
RUST_LOG=debug cargo test
```

### Benchmarking

```bash
cargo bench
```

## 🗺️ OpenStreetMap Integration

To use real-world routing data:

1. Download OSM data for your region from [Geofabrik](https://download.geofabrik.de/)
2. Import using the OSM importer:

```bash
cargo run --release --bin osm-importer -- --input region.osm.pbf
```

3. Configure the database URL in `.env`:

```bash
DATABASE_URL=postgresql://user:password@localhost:5432/turbo
```

## 🤝 Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for details on how to get started.

## 📜 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- Inspired by research in vehicle routing optimization
- Uses [Actix](https://actix.rs/) for the REST API
- Uses [Tonic](https://github.com/hyperium/tonic) for gRPC

## 📧 Contact

- **Author**: Sepehr Mohseni
- **Email**: isepehrmohseni@gmail.com
- **LinkedIn**: [linkedin.com/in/sepehr-mohseni](https://linkedin.com/in/sepehr-mohseni)

## ⭐ Support

If you find this project useful, please consider giving it a star on GitHub!
