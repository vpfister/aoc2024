use std::iter::zip;
use anyhow::Result;

pub fn solve(data: &str) -> Result<String> {
    let count: i32 = data
        .lines()
        .map(|line| {
            line
                .split_whitespace()
                .map(|number| number.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .filter_map(|levels| {
            let diffs = zip(levels.iter(), levels.iter().skip(1))
                .map(|(left, right)| right - left)
                .collect::<Vec<_>>();
            if diffs.len() == 0 {
                return None
            }
            let first_diff = diffs[0];
            for diff in diffs {
                if diff * first_diff <= 0 || i32::abs(diff) < 1 || i32::abs(diff) > 3 {
                    return None
                }
            }
            Some(1)
        })
        .sum();
    Ok(count.to_string())
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    Ok("0".to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use super::*;

    static TEST_FILE: &'static str = "data/year_2024/day_02_test_input.txt";

    #[test]
    fn test() {
        let data= fs::read_to_string(TEST_FILE).unwrap();
        let actual: u32 = solve(data.as_str()).unwrap().parse().unwrap();
        assert_eq!(actual, 2);
    }

    #[test]
    fn test_part2() {
        let data= fs::read_to_string(TEST_FILE).unwrap();
        let actual: u32 = solve2(data.as_str()).unwrap().parse().unwrap();
        assert_eq!(actual, 0);
    }
}