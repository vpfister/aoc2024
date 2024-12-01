use std::collections::HashMap;
use anyhow::Result;

pub fn solve(data: &str) -> Result<String> {
    let (left, right) = get_sorted_lists(data);
    let sum: i32 = core::iter::zip(left.iter(), right.iter())
        .map(|(x0, x1)| i32::abs(x0 - x1))
        .sum();
    Ok(sum.to_string())
}

fn get_sorted_lists(data: &str) -> (Vec<i32>, Vec<i32>) {
    let values = data
        .lines()
        .map(|s| {
            s
                .split_whitespace()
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

pub fn solve2(data: &str) -> Result<String> {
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
        }).sum();
    Ok(v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    static DATA: &'static str = r"3   4
4   3
2   5
1   3
3   9
3   3";


    #[test]
    fn test() {
        let actual: u32 = solve(DATA).unwrap().parse().unwrap();
        assert_eq!(actual, 11);
    }

    #[test]
    fn test_part2() {
        let actual: u32 = solve2(DATA).unwrap().parse().unwrap();
        assert_eq!(actual, 31);
    }
}