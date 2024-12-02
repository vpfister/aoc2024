use anyhow::Result;
use std::collections::HashMap;

pub fn solve(data: &str) -> Result<i32> {
    let (left, right) = get_sorted_lists(data);
    let sum: i32 = core::iter::zip(left.iter(), right.iter())
        .map(|(x0, x1)| i32::abs(x0 - x1))
        .sum();
    Ok(sum)
}

fn get_sorted_lists(data: &str) -> (Vec<i32>, Vec<i32>) {
    let values = data
        .lines()
        .map(|s| {
            s.split_whitespace()
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<i32>>()
        })
        .collect::<Vec<_>>();
    let mut v0 = values.iter().map(|row| row[0]).collect::<Vec<i32>>();
    let mut v1 = values.iter().map(|row| row[1]).collect::<Vec<i32>>();
    v0.sort();
    v1.sort();
    (v0, v1)
}

pub fn solve2(data: &str) -> Result<i32> {
    let (left, right) = get_sorted_lists(data);
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for value in right {
        if let Some(count) = counts.get_mut(&value) {
            *count += 1;
        } else {
            counts.insert(value, 1);
        }
    }
    let v: i32 = left
        .iter()
        .filter_map(|x| {
            if let Some(count) = counts.get(&x) {
                Some(count * x)
            } else {
                None
            }
        })
        .sum();
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_01_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 11);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 31);
    }
}
