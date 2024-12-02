use anyhow::Result;
use itertools::{chain, Itertools};

static SYMBOLS: &[char] = &[
    '`', '~', '!', '@', '#', '$', '%', '^', '&', '*', '(', ')', '_', '-', '+', '=', '{', '[', '}',
    ']', '|', '\\', ':', ';', '"', '\'', '<', ',', '>', '?', '/',
];
static NON_DIGITS: &[char] = &[
    '.', '`', '~', '!', '@', '#', '$', '%', '^', '&', '*', '(', ')', '_', '-', '+', '=', '{', '[',
    '}', ']', '|', '\\', ':', ';', '"', '\'', '<', ',', '>', '?', '/',
];

#[allow(unused_variables)]

pub fn solve(data: &str) -> Result<i32> {
    let size = data.lines().take(1).collect::<Vec<_>>()[0].len();
    let blank = ".".repeat(size);
    let lines = chain!([blank.as_str()], data.lines(), [blank.as_str()]);

    let total = lines
        .map(|line| (line, parse_line(line)))
        .tuple_windows()
        .map(|(prev, cur, next)| {
            let (prev_line, _) = prev;
            let (cur_line, cur_numbers) = cur;
            let (next_line, _) = next;
            let n = cur_line.len();

            cur_numbers
                .iter()
                .filter_map(|(index, len, value)| {
                    let i0 = match index {
                        i if i > &0 => i - 1,
                        _ => 0,
                    };
                    let i1 = match index + len + 1 {
                        i if i <= n => i,
                        _ => n,
                    };
                    if prev_line[i0..i1].contains(SYMBOLS)
                        || cur_line[i0..i1].contains(SYMBOLS)
                        || next_line[i0..i1].contains(SYMBOLS)
                    {
                        Some(value)
                    } else {
                        None
                    }
                })
                .sum::<u32>()
        })
        .sum::<u32>();
    Ok(total as i32)
}

fn parse_line(line: &str) -> Vec<(usize, usize, u32)> {
    let mut i = 0;
    let mut items: Vec<(usize, usize, u32)> = Vec::new();
    for item in line.split(NON_DIGITS) {
        if !item.is_empty() {
            if let Err(e) = item.parse::<u32>() {
                println!("line: {}: {}", line, e);
                println!("i = {}, item = {}", i, item);
            }
            items.push((i, item.len(), item.parse().unwrap()));
        }
        i += item.len() + 1;
    }
    items
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2023/day_03_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 4361);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[test]
    fn test_parse_line() {
        let actual = parse_line("467..114..");
        assert_eq!(actual.len(), 2);
    }
}
