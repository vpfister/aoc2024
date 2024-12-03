use anyhow::Result;
use regex::Regex;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i32> {
    let re = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)")?;
    let mut res = 0;
    for (_, [left, right]) in re.captures_iter(data).map(|c| c.extract()) {
        res += left.parse::<i32>()? * right.parse::<i32>()?;
    }
    Ok(res)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_03_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 161);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }
}
