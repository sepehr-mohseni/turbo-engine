# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial open source release

## [1.0.0] - 2025-11-07

### Added

#### Core Features

- High-performance VRP solver with adaptive algorithm selection
- 12+ optimization algorithms:
  - **Construction Heuristics**: Nearest Neighbor, Best Insertion, Savings, Sweep, Solomon I1
  - **Local Search**: 2-opt, Relocate, Exchange, Or-opt, Cross-exchange, Ejection Chains
  - **Metaheuristics**: ALNS, HGS, Simulated Annealing, Tabu Search
- Support for complex constraints:
  - Time windows
  - Vehicle capacity
  - Skills and compatibility
  - Job priorities
  - Multiple depots

#### Performance Features

- Parallel construction heuristics
- Granular neighborhood search
- Delta evaluation for efficient cost calculation
- Move caching for improved performance
- Solution pool management

#### APIs and Integration

- RESTful API with Actix-web
- gRPC API with Tonic
- Command-line interface
- Library interface for Rust integration
- OpenStreetMap integration for real-world routing
- PostgreSQL/PostGIS support for persistent data

#### Developer Experience

- Comprehensive documentation
- Example problems and solutions
- Docker support with Docker Compose
- Database migrations with Diesel
- Protocol Buffers definitions

### Documentation

- README with quick start guide
- CONTRIBUTING guide for contributors
- CODE_OF_CONDUCT for community
- GitHub issue templates (bug, feature, question)
- Pull request template
- API documentation
- Examples and use cases

### Infrastructure

- MIT License
- Docker containerization
- GitHub-ready repository structure
- Comprehensive .gitignore
- Environment variable configuration

## Project Goals

TurboTrack Engine aims to provide:

- **Performance**: Fast solving for real-world problems
- **Flexibility**: Support for diverse VRP variants
- **Scalability**: Handle problems from small to large
- **Accessibility**: Easy integration via multiple APIs
- **Quality**: High-quality solutions through advanced algorithms

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for ways to get started.

## License

This project is licensed under the MIT License - see [LICENSE](LICENSE) for details.

---

**Note**: Version numbers follow [Semantic Versioning](https://semver.org/):

- MAJOR version for incompatible API changes
- MINOR version for backwards-compatible functionality additions
- PATCH version for backwards-compatible bug fixes
