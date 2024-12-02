use anyhow::Result;

pub fn solve(data: &str) -> Result<i32> {
    let result: u32 = data
        .lines()
        .map(|line| {
            let mut s: &str = line.trim();
            let mut left: u32 = 0;
            let mut right: u32 = 0;
            if let Some((digit, new_s)) = pop_digit_left(s, false) {
                left = digit;
                s = new_s;
            }
            if let Some((digit, _)) = pop_digit_right(s, false) {
                right = digit;
            }
            left * 10 + right
        })
        .sum();
    Ok(result as i32)
}

static DIGITS: [(&str, u32); 9] = [
    ("one", 1),
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
];

fn pop_digit_left(s: &str, allow_literals: bool) -> Option<(u32, &str)> {
    let mut s = s;
    while !s.is_empty() {
        let first = s.chars().next().unwrap().to_digit(10);
        if let Some(value) = first {
            return Some((value, s));
        } else if allow_literals {
            for (pattern, value) in DIGITS {
                if s.starts_with(pattern) {
                    return Some((value, s));
                }
            }
        }
        s = &s[1..]
    }
    None
}

fn pop_digit_right(s: &str, allow_literals: bool) -> Option<(u32, &str)> {
    let mut s = s;
    while !s.is_empty() {
        let last = s.chars().rev().next().unwrap().to_digit(10);
        if let Some(value) = last {
            return Some((value, s));
        } else if allow_literals {
            for (pattern, value) in DIGITS {
                if s.ends_with(pattern) {
                    return Some((value, s));
                }
            }
        }
        s = &s[..s.len() - 1];
    }
    None
}

#[allow(unused)]
pub fn solve2(data: &str) -> Result<i32> {
    let result: u32 = data
        .lines()
        .map(|line| {
            let mut s: &str = line.trim();
            let mut left: u32 = 0;
            let mut right: u32 = 0;
            if let Some((digit, new_s)) = pop_digit_left(s, true) {
                left = digit;
                s = new_s;
            }
            if let Some((digit, _)) = pop_digit_right(s, true) {
                right = digit;
            }
            left * 10 + right
        })
        .sum();
    Ok(result as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2023/day_01_test_input.txt";
    static TEST_FILE_2: &'static str = "data/year_2023/day_01_test_input_2.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 142);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE_2).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 281);
    }
}
