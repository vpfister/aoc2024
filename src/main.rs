use clap::Parser;
use std::fs;
use anyhow::{anyhow, Context, Result};

mod puzzles;

use crate::puzzles::*;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
/// Arguments for the puzzle solver
struct Args {
    /// The day of the puzzle
    // #[arg(short, long)]
    day: i32,

    /// Whether to run the puzzle in test mode
    #[arg(short, long)]
    test: bool,

    /// Whether to print verbose
    #[arg(short, long)]
    verbose: bool,

    /// Use a specific data file for the puzzle
    #[arg(short, long)]
    file: Option<String>,
}

fn main() -> Result<()> {
    // prepare
    let args = Args::parse();
    let data = read_data(args.day, args.test, args.verbose, args.file)
        .with_context(|| "failed to load data")?;
    if args.verbose {
        println!("Solving day {}", args.day);
    }

    // solve
    let answer = match args.day {
        1 => day01::solve(&data),
        _ => Err(anyhow!("not a valid day: {}", args.day)),
    };

    // show answer
    let answer = answer?;
    println!("Answer: {}", answer);
    Ok(())
}

/// Reads the data from a file in the `data` directory
fn read_data(day: i32, is_test: bool, is_verbose: bool, path: Option<String>) -> Result<String> {
    if is_verbose && is_test {
        println!("Running in test mode");
    }
    let path = match path {
        Some(p) => p,
        None => match is_test {
            true => format!("data/day_{:02}_test_input.txt", day),
            false => format!("data/day_{:02}_input.txt", day)
        }
    };

    if is_verbose {
        println!("Using data from file: {}", &path);
    }

    let data = fs::read_to_string(&path)
        .with_context(|| format!("cannot read file `{}`", &path))?;
    if is_verbose {
        println!("Input contains {} characters", data.len());
    }
    Ok(data)
}
