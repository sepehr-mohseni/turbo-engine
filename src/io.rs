//! Input/Output parsing and serialization for VRP problems.
//!
//! This module provides utilities for reading VRP problem instances from JSON
//! and writing solutions back to JSON format.

use crate::models::{input::Input, output::Output};
use crate::Result;
use std::io::{Read, Write};

/// Parses and validates VRP input from a reader.
///
/// # Arguments
///
/// * `reader` - Any type implementing `Read` (file, stdin, string, etc.)
///
/// # Returns
///
/// A validated `Input` instance ready for solving.
///
/// # Errors
///
/// Returns an error if:
/// - JSON is malformed
/// - Input validation fails (duplicate IDs, invalid constraints, etc.)
pub fn parse_input<R: Read>(reader: R) -> Result<Input> {
    let input: Input = serde_json::from_reader(reader)?;
    input.validate()?;
    Ok(input)
}

/// Parses and validates VRP input from a JSON string.
///
/// # Arguments
///
/// * `json` - JSON string containing the VRP problem
///
/// # Returns
///
/// A validated `Input` instance ready for solving.
///
/// # Errors
///
/// Returns an error if:
/// - JSON is malformed
/// - Input validation fails
pub fn parse_input_str(json: &str) -> Result<Input> {
    let input: Input = serde_json::from_str(json)?;
    input.validate()?;
    Ok(input)
}

/// Writes VRP solution output to a writer in pretty-printed JSON format.
///
/// # Arguments
///
/// * `writer` - Any type implementing `Write` (file, stdout, string, etc.)
/// * `output` - The VRP solution to serialize
///
/// # Errors
///
/// Returns an error if writing or JSON serialization fails.
pub fn write_output<W: Write>(writer: W, output: &Output) -> Result<()> {
    serde_json::to_writer_pretty(writer, output)?;
    Ok(())
}

/// Converts VRP solution output to a pretty-printed JSON string.
///
/// # Arguments
///
/// * `output` - The VRP solution to serialize
///
/// # Returns
///
/// A JSON string containing the solution.
///
/// # Errors
///
/// Returns an error if JSON serialization fails.
pub fn write_output_str(output: &Output) -> Result<String> {
    Ok(serde_json::to_string_pretty(output)?)
}

