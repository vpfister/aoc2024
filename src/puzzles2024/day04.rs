use anyhow::Result;
use itertools::{EitherOrBoth, Itertools};
use std::collections::HashSet;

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
    let (grid, row_count, col_count) = parse_grid(data);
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

fn parse_grid(data: &str) -> (Vec<Vec<char>>, usize, usize) {
    let grid = data
        .lines()
        .map(|line| line.trim().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let row_count = grid.len();
    let col_count = grid[0].len();
    (grid, row_count, col_count)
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
    let (grid, row_count, col_count) = parse_grid(data);
    let allowed = HashSet::from(["AMMSS", "AMSSM", "ASSMM", "ASMMS"]);
    let result = (1..row_count - 1)
        .cartesian_product(1..col_count - 1)
        .filter(|(i, j)| {
            let i = usize::try_from(*i).unwrap();
            let j = usize::try_from(*j).unwrap();
            let i_m_1 = usize::try_from(i - 1).unwrap();
            let j_m_1 = usize::try_from(j - 1).unwrap();
            let x = [
                grid[i][j],
                grid[i_m_1][j_m_1],
                grid[i_m_1][j + 1],
                grid[i + 1][j + 1],
                grid[i + 1][j_m_1],
            ]
            .iter()
            .collect::<String>();
            allowed.contains(x.as_str())
        })
        .count();
    Ok(result as i32)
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
        assert_eq!(actual, 9);
    }
}
