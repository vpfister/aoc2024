use anyhow::Result;
use itertools::Itertools;

/// Solution for day 02 - part 1
pub fn solve(data: &str) -> Result<String> {
    let count: usize = parse_reports(data)
        .filter(|levels| are_levels_ok(levels))
        .count();
    Ok(count.to_string())
}

/// parse the reports into an Iterator of Vec<i32>
fn parse_reports(data: &str) -> impl Iterator<Item = Vec<i32>> + use<'_> {
    data.lines().map(|line| {
        line.split_whitespace()
            .map(|number| number.parse::<i32>().unwrap())
            .collect::<Vec<_>>()
    })
}

/// check the levels of one report
fn are_levels_ok(levels: &Vec<i32>) -> bool {
    let diffs = levels
        .iter()
        .tuple_windows()
        .map(|(left, right)| right - left);
    let is_monotonous = diffs
        .clone()
        .tuple_windows()
        .all(|(prev_diff, cur_diff)| prev_diff * cur_diff > 0);
    if !is_monotonous {
        false
    } else {
        diffs
            .clone()
            .all(|diff| i32::abs(diff) >= 1 && i32::abs(diff) <= 3)
    }
}

/// check the levels of one report with the tolerance introduced in part 2
fn are_levels_ok_with_tolerance(levels: &Vec<i32>) -> bool {
    (0..levels.len())
        .map(|i| skip_level(&levels, i))
        .any(|skipped_levels| are_levels_ok(&skipped_levels))
}

/// returns a copy of levels with the element at `index` removed
fn skip_level(levels: &Vec<i32>, index: usize) -> Vec<i32> {
    let index = index;
    levels
        .iter()
        .enumerate()
        .filter_map(
            move |(i, level)| {
                if i == index {
                    None
                } else {
                    Some(*level)
                }
            },
        )
        .collect()
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    let count: usize = parse_reports(data)
        .filter(|levels| are_levels_ok_with_tolerance(levels))
        .count();
    Ok(count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_02_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual: u32 = solve(data.as_str()).unwrap().parse().unwrap();
        assert_eq!(actual, 2);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual: u32 = solve2(data.as_str()).unwrap().parse().unwrap();
        assert_eq!(actual, 4);
    }
}
