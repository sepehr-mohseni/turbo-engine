use std::io::{stdin, stdout};
use turbo_engine::{io, Error, Solver};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Error> {
    let input = io::parse_input(stdin())?;

    let solver = Solver::new(input)?;

    let solver_mode = std::env::var("SOLVER_MODE").unwrap_or_else(|_| "adaptive".to_string());

    let output = match solver_mode.as_str() {
        "basic" => solver.solve()?,
        "local" => solver.solve_with_local_search()?,
        "alns" => solver.solve_with_optimization()?,
        "hgs" => solver.solve_with_hgs()?,
        "adaptive" | _ => solver.solve_adaptive()?,
    };

    io::write_output(stdout(), &output)?;

    Ok(())
}
