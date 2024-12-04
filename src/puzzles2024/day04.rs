use anyhow::Result;
use itertools::{EitherOrBoth, Itertools};

static DIRECTIONS: [(i32, i32); 8] = [
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
];

const XMAS: &'static str = "XMAS";

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i32> {
    let grid = data
        .lines()
        .map(|line| line.trim().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let row_count = grid.len();
    let col_count = grid[0].len();
    let result = (0..row_count)
        .cartesian_product(0..col_count)
        .cartesian_product(DIRECTIONS)
        .filter(|((row, col), direction)| {
            walk((*row, *col), (row_count, col_count), *direction, XMAS.len())
                .map(|(i, j)| grid[i][j])
                .zip_longest(XMAS.chars())
                .all(|value| match value {
                    EitherOrBoth::Both(actual, expected) => actual == expected,
                    _ => false,
                })
        })
        .count();
    Ok(result as i32)
}

fn walk(
    location: (usize, usize),
    size: (usize, usize),
    direction: (i32, i32),
    length: usize,
) -> Walk {
    Walk {
        location: (location.0 as i32, location.1 as i32),
        direction,
        size,
        length,
    }
}

struct Walk {
    location: (i32, i32),
    direction: (i32, i32),
    size: (usize, usize),
    length: usize,
}

impl Iterator for Walk {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if self.length == 0 {
            return None;
        }
        let i = usize::try_from(self.location.0).ok()?;
        let j = usize::try_from(self.location.1).ok()?;
        self.location.0 += self.direction.0;
        self.location.1 += self.direction.1;
        self.length -= 1;

        if (i < self.size.0) && (j < self.size.1) {
            Some((i, j))
        } else {
            None
        }
    }
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_04_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 18);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }
}
