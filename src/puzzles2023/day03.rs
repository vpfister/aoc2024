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

static BLANK: &'static str = ".";
#[allow(unused_variables)]

pub fn solve(data: &str) -> Result<i32> {
    let lines = pad_lines(data);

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
                    if has_symbol(prev_line, *index, *len)
                        || has_symbol(cur_line, *index, *len)
                        || has_symbol(next_line, *index, *len)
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

fn pad_lines(data: &str) -> impl Iterator<Item = &str> + use<'_> {
    let lines = chain!([BLANK], data.lines(), [BLANK]);
    lines
}

fn has_symbol(line: &str, index: usize, len: usize) -> bool {
    let n = line.len();
    let i0 = match index {
        i if i > 0 && i <= n => i - 1,
        _ => 0,
    };
    let i1 = match index + len + 1 {
        i if i <= n => i,
        _ => n,
    };
    line[i0..i1].contains(SYMBOLS)
}

fn parse_line(line: &str) -> Vec<(usize, usize, u32)> {
    let mut i = 0;
    let mut items: Vec<(usize, usize, u32)> = Vec::new();
    for item in line.split(NON_DIGITS) {
        if !item.is_empty() {
            items.push((i, item.len(), item.parse().unwrap()));
        }
        i += item.len() + 1;
    }
    items
}

pub fn solve2(data: &str) -> Result<i32> {
    let lines = pad_lines(data);

    let total = lines
        .map(|line| (line, parse_line(line)))
        .tuple_windows()
        .map(|(prev, cur, next)| {
            let (_, prev_numbers) = prev;
            let (cur_line, cur_numbers) = cur;
            let (_, next_numbers) = next;

            let gears = cur_line
                .match_indices('*')
                .filter_map(|(gear_index, _)| {
                    let numbers = chain!(&prev_numbers, &cur_numbers, &next_numbers)
                        .filter_map(|(index, len, value)| {
                            if gear_index + 1 >= *index && gear_index <= index + len {
                                Some(value)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    if numbers.len() == 2 {
                        Some(numbers[0] * numbers[1])
                    } else {
                        None
                    }
                })
                .sum::<u32>();
            gears
        })
        .sum::<u32>();
    Ok(total as i32)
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
        assert_eq!(actual, 467835);
    }

    #[test]
    fn test_parse_line() {
        let actual = parse_line("467..114..");
        assert_eq!(actual.len(), 2);
    }
}
