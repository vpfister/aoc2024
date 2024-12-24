use anyhow::{anyhow, Context, Result};
use clap::Parser;
use env_logger::Builder;
use log::LevelFilter;
use std::fs;

mod puzzles2023;
mod puzzles2024;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
/// Arguments for the puzzle solver
struct Args {
    /// The day of the puzzle
    day: u32,

    /// The day of the puzzle
    #[arg(short, long, default_value_t = 1)]
    part: u32,

    /// The day of the puzzle
    #[arg(short, long, default_value_t = 2024)]
    year: u32,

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

enum Part {
    Part1,
    Part2,
}

fn main() -> Result<()> {
    setup_logger();

    // prepare
    let args = Args::parse();
    let data = read_data(&args).with_context(|| "failed to load data")?;
    let part = match args.part {
        1 => Ok(Part::Part1),
        2 => Ok(Part::Part2),
        _ => Err(anyhow!("invalid part {}", args.part)),
    }?;
    if args.verbose {
        log::set_max_level(log::LevelFilter::Debug);
        log::info!(
            "Solving day {} of year {} (part {})",
            args.day,
            args.year,
            args.part
        );
    } else {
        log::set_max_level(log::LevelFilter::Warn);
    }

    // solve
    let answer =
        match args.year {
            2023 => match args.day {
                1 => match part {
                    Part::Part1 => puzzles2023::day01::solve(&data),
                    Part::Part2 => puzzles2023::day01::solve2(&data),
                },
                2 => match part {
                    Part::Part1 => puzzles2023::day02::solve(&data),
                    Part::Part2 => puzzles2023::day02::solve2(&data),
                },
                3 => match part {
                    Part::Part1 => puzzles2023::day03::solve(&data),
                    Part::Part2 => puzzles2023::day03::solve2(&data),
                },
                _ => Err(anyhow!("not a valid day in {}: {}", args.year, args.day)),
            }
            .and_then(|result| Ok(result.to_string())),
            2024 => {
                match args.day {
                    1 => match part {
                        Part::Part1 => puzzles2024::day01::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day01::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    2 => match part {
                        Part::Part1 => puzzles2024::day02::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day02::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    3 => match part {
                        Part::Part1 => puzzles2024::day03::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day03::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    4 => match part {
                        Part::Part1 => puzzles2024::day04::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day04::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    5 => match part {
                        Part::Part1 => puzzles2024::day05::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day05::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    // 6 => match part {
                    //     Part::Part1 => puzzles2024::day06::solve(&data).and_then(|result| Ok(result.to_string())),
                    //     Part::Part2 => puzzles2024::day06::solve2(&data).and_then(|result| Ok(result.to_string())),
                    // },
                    7 => match part {
                        Part::Part1 => puzzles2024::day07::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day07::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    8 => match part {
                        Part::Part1 => puzzles2024::day08::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day08::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    9 => match part {
                        Part::Part1 => puzzles2024::day09::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day09::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    11 => match part {
                        Part::Part1 => puzzles2024::day11::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day11::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    12 => match part {
                        Part::Part1 => puzzles2024::day12::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day12::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    13 => match part {
                        Part::Part1 => puzzles2024::day13::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day13::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    14 => match part {
                        Part::Part1 => puzzles2024::day14::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day14::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    15 => match part {
                        Part::Part1 => puzzles2024::day15::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day15::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    16 => match part {
                        Part::Part1 => puzzles2024::day16::solve(&data)
                            .and_then(|result| Ok(result.to_string())),
                        Part::Part2 => puzzles2024::day16::solve2(&data)
                            .and_then(|result| Ok(result.to_string())),
                    },
                    17 => match part {
                        Part::Part1 => puzzles2024::day17::solve(&data),
                        Part::Part2 => puzzles2024::day17::solve2(&data),
                    },
                    18 => match part {
                        Part::Part1 => puzzles2024::day18::solve(&data),
                        Part::Part2 => puzzles2024::day18::solve2(&data),
                    },
                    19 => match part {
                        Part::Part1 => puzzles2024::day19::solve(&data),
                        Part::Part2 => puzzles2024::day19::solve2(&data),
                    },
                    20 => match part {
                        Part::Part1 => puzzles2024::day20::solve(&data),
                        Part::Part2 => puzzles2024::day20::solve2(&data),
                    },
                    21 => match part {
                        Part::Part1 => puzzles2024::day21::solve(&data),
                        Part::Part2 => puzzles2024::day21::solve2(&data),
                    },
                    22 => match part {
                        Part::Part1 => puzzles2024::day22::solve(&data),
                        Part::Part2 => puzzles2024::day22::solve2(&data),
                    },
                    23 => match part {
                        Part::Part1 => puzzles2024::day23::solve(&data),
                        Part::Part2 => puzzles2024::day23::solve2(&data),
                    },
                    24 => match part {
                        Part::Part1 => puzzles2024::day24::solve(&data),
                        Part::Part2 => puzzles2024::day24::solve2(&data),
                    },
                    _ => Err(anyhow!("not a valid day in {}: {}", args.year, args.day)),
                }
            }
            _ => Err(anyhow!("not a valid year: {}", args.year)),
        };

    // show answer
    let answer = answer?;
    println!("Answer: {}", answer);
    Ok(())
}

fn setup_logger() {
    Builder::new().filter_level(LevelFilter::Info).init();
}

/// Reads the data from a file in the `data` directory
fn read_data(args: &Args) -> Result<String> {
    if args.verbose && args.test {
        println!("Running in test mode");
    }
    let path = match &args.file {
        Some(file) => file.clone(),
        None => match &args.test {
            true => format!(
                "data/year_{:04}/day_{:02}_test_input.txt",
                args.year, args.day
            ),
            false => format!("data/year_{:04}/day_{:02}_input.txt", args.year, args.day),
        },
    };

    if args.verbose {
        log::debug!("Using data from file: {}", &path);
    }

    let data =
        fs::read_to_string(&path).with_context(|| format!("cannot read file `{}`", &path))?;
    if args.verbose {
        log::debug!("Input contains {} characters", data.len());
    }
    Ok(data)
}
