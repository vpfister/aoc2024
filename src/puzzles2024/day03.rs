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
    let res = iter_doing(data).map(|block| solve(&block).unwrap()).sum();
    Ok(res)
}

/// iterate on substrings of data, ignoring segments between "don't()" and "do()"
fn iter_doing(data: &str) -> SplitPattern {
    SplitPattern {
        inner: data,
        start_index: 0,
    }
}

struct SplitPattern<'a> {
    inner: &'a str,
    start_index: usize,
}

impl<'a> Iterator for SplitPattern<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.start_index >= self.inner.len() {
            return None;
        }
        let start = self.start_index;
        let mut end = self.inner.len();
        let mut new_start = end;

        if let Some(index) = self.inner[start..].find("don't()") {
            end = start + index;
            if let Some(index) = self.inner[end..].find("do()") {
                new_start = end + index + 4;
            }
        }
        self.start_index = new_start;
        Some(&self.inner[start..end])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_03_test_input.txt";
    static TEST_FILE_PART_2: &'static str = "data/year_2024/day_03_test_input_part2.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 161);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE_PART_2).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 48);
    }
}
