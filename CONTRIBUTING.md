# Contributing to TurboEngine

Thank you for your interest in contributing to TurboEngine! This document provides guidelines and instructions for contributing.

## 🌟 Ways to Contribute

- **Report Bugs**: Submit detailed bug reports with reproduction steps
- **Suggest Features**: Propose new features or improvements
- **Submit Pull Requests**: Fix bugs, add features, or improve documentation
- **Improve Documentation**: Help make our docs clearer and more comprehensive
- **Review Code**: Provide feedback on pull requests
- **Share**: Tell others about TurboTrack

## 🐛 Reporting Bugs

Before submitting a bug report:

1. Check if the bug has already been reported in [Issues](https://github.com/sepehr-mohseni/turbo-engine/issues)
2. Use the latest version of the code
3. Collect relevant information (OS, Rust version, error messages)

When reporting a bug, include:

- **Clear title and description**
- **Steps to reproduce** the issue
- **Expected behavior** vs actual behavior
- **Code samples** or test cases
- **Error messages** and stack traces
- **Environment details** (OS, Rust version, etc.)

## 💡 Suggesting Features

Feature suggestions are welcome! When proposing a feature:

1. Check if it's already been suggested
2. Provide a clear use case
3. Explain why it would be valuable
4. Consider the scope and complexity

## 🔧 Development Setup

### Prerequisites

- Rust 1.89 or higher
- PostgreSQL with PostGIS (for routing features)
- Protocol Buffers compiler
- Git

### Setup Steps

```bash
# Fork and clone the repository
git clone https://github.com/sepehr-mohseni/turbo-engine.git
cd turbo-engine

# Build the project
cargo build

# Run tests
cargo test

# Run with examples
cargo run --example basic_vrp
```

### Environment Configuration

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

## 📝 Pull Request Process

### Before Submitting

1. **Create an issue** first to discuss major changes
2. **Fork the repository** and create a feature branch
3. **Follow code style** guidelines (see below)
4. **Write tests** for new functionality
5. **Update documentation** as needed
6. **Ensure all tests pass**: `cargo test`
7. **Run clippy**: `cargo clippy -- -D warnings`
8. **Format code**: `cargo fmt`

### Branch Naming

Use descriptive branch names:

- `feature/add-tabu-search`
- `bugfix/fix-time-window-validation`
- `docs/update-api-examples`
- `refactor/optimize-delta-eval`

### Commit Messages

Write clear, concise commit messages:

- Use present tense ("Add feature" not "Added feature")
- Use imperative mood ("Move cursor to..." not "Moves cursor to...")
- Limit first line to 72 characters
- Reference issues: `Fixes #123` or `Closes #456`

Example:

```
Add tabu search metaheuristic

- Implement basic tabu search algorithm
- Add tabu list management
- Include diversification strategy
- Add unit tests and benchmarks

Fixes #123
```

### Submitting the PR

1. **Push your branch** to your fork
2. **Open a pull request** against `main`
3. **Fill out the PR template** completely
4. **Link related issues**
5. **Respond to feedback** promptly

## 🎨 Code Style Guidelines

### Rust Style

Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/):

```rust
// Good: Clear, idiomatic Rust
pub fn calculate_distance(from: &Location, to: &Location) -> f64 {
    let dx = from.x - to.x;
    let dy = from.y - to.y;
    (dx * dx + dy * dy).sqrt()
}

// Use descriptive variable names
let total_distance = route.calculate_total_distance();

// Prefer iterators over loops where appropriate
let unassigned_jobs: Vec<_> = jobs
    .iter()
    .filter(|job| !job.is_assigned())
    .collect();
```

### Documentation

- Add doc comments for public APIs
- Include examples in doc comments
- Document error cases
- Keep comments up-to-date

````rust
/// Calculates the insertion cost for a job at a specific position.
///
/// # Arguments
///
/// * `job` - The job to insert
/// * `route` - The route to insert into
/// * `position` - The insertion position
///
/// # Returns
///
/// The cost increase from the insertion, or an error if insertion is infeasible.
///
/// # Example
///
/// ```
/// use turbo_engine::{Job, Route};
/// 
/// let job = Job::new("job1", location, demand);
/// let cost = calculate_insertion_cost(&job, &route, 2)?;
/// ```
pub fn calculate_insertion_cost(
    job: &Job,
    route: &Route,
    position: usize,
) -> Result<f64> {
    // Implementation
}
````

### Testing

Write comprehensive tests:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insertion_cost_basic() {
        let job = create_test_job();
        let route = create_test_route();

        let cost = calculate_insertion_cost(&job, &route, 0).unwrap();

        assert!(cost > 0.0);
        assert!(cost < 1000.0);
    }

    #[test]
    fn test_insertion_cost_invalid_position() {
        let job = create_test_job();
        let route = create_test_route();

        let result = calculate_insertion_cost(&job, &route, 999);

        assert!(result.is_err());
    }
}
```

## 🔍 Code Review

All submissions require review. We look for:

- **Correctness**: Does it work as intended?
- **Performance**: Is it efficient?
- **Readability**: Is it clear and maintainable?
- **Tests**: Are there adequate tests?
- **Documentation**: Is it well documented?

## 📚 Documentation

Help improve documentation:

- Fix typos and unclear explanations
- Add examples and use cases
- Update outdated information
- Translate documentation

## 🏗️ Project Architecture

Understanding the codebase:

```
src/
├── algorithms/          # Core VRP algorithms
│   ├── construction/   # Initial solution builders
│   ├── local_search/   # Improvement heuristics
│   └── meta/           # Metaheuristics (ALNS, HGS)
├── models/             # Data structures (Input, Output, Solution)
├── solver/             # Main solver engine and evaluator
├── routing/            # Real-world routing integration
├── utils/              # Helper functions
└── bin/                # Binary executables (REST, gRPC servers)
```

## 🤔 Questions?

- Open an issue with the `question` label
- Join our discussions
- Email: isepehrmohseni@gmail.com

## 📜 Code of Conduct

Please note we have a [Code of Conduct](CODE_OF_CONDUCT.md). Please follow it in all interactions.

## 🙏 Thank You!

Every contribution, no matter how small, is valuable. Thank you for helping make TurboEngine better!
