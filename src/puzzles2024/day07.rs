use anyhow::{anyhow, Result};
use itertools::Itertools;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i32> {
    let result = data.lines().filter_map(|line| {
        let (test_value, operands) = parse_line(line).unwrap();
        match is_equation_possible(test_value, &operands) {
            true => Some(test_value),
            false => None,
        }
    })
        .sum::<u32>();
    Ok(result as i32)
}

fn parse_line(line: &str) -> Result<(u32, Vec<u32>)> {
    let (test_value, operands) = line.split_once(':').unwrap();
    let test_value = test_value.parse::<u32>()?;
    let operands = operands
        .trim()
        .split(' ')
        .map(|value| {
            value
                .parse::<u32>()
                .or_else(|err| Err(anyhow!("bad input: '{value}' ({err})")))
        })
        .collect::<Result<Vec<u32>>>()?;
    Ok((test_value, operands))
}

fn is_equation_possible(test_value: u32, operands: &Vec<u32>) -> bool {
    true
}

enum Operator {
    Plus,
    Times,
}



#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    Ok(0 as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_07_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 3749);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }
}
