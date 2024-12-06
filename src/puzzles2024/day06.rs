use anyhow::{anyhow, Error, Result};
use std::str::FromStr;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i32> {
    Ok(0)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    Ok(0)
}

struct Map {
    row_index: Vec<Vec<usize>>,
    col_index: Vec<Vec<usize>>,
    guard: Guard,
}

impl FromStr for Map {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut row_index: Vec<Vec<usize>> = Vec::new();
        let mut col_index: Vec<Vec<usize>> = Vec::new();
        let mut guard = Option::<Guard>::None;

        let num_cols = s
            .lines()
            .take(1)
            .map(|line| line.trim().len())
            .collect::<Vec<_>>()[0];
        (0..num_cols).for_each(|_| col_index.push(vec![]));

        s.lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .enumerate()
            .map(|(row, line)| {
                let mut row_data = Vec::<usize>::new();
                line.char_indices()
                    .map(|(col, c)| {
                        match c {
                            '#' => {
                                row_data.push(col);
                                col_index[col].push(row);
                            }
                            '^' => guard = Some(Guard::new(row, col, Direction::Up)),
                            '>' => guard = Some(Guard::new(row, col, Direction::Up)),
                            '<' => guard = Some(Guard::new(row, col, Direction::Left)),
                            'v' => guard = Some(Guard::new(row, col, Direction::Right)),
                            '.' => {}
                            _ => {
                                return Err(anyhow!("invalid char '{c}' at ({row}, {col})"));
                            }
                        }
                        Ok(())
                    })
                    .collect::<Result<Vec<_>>>()?;
                row_index.push(row_data);
                Ok(())
            })
            .collect::<Result<Vec<_>>>()?;

        match guard {
            None => Err(anyhow!("guard not found")),
            Some(guard) => Ok(Map {
                row_index,
                col_index,
                guard,
            }),
        }
    }
}

impl Map {
    fn next_guard_position(&self, guard: Guard) -> GuardMove {
        match guard.direction {
            Direction::Up => match find_largest_below(&self.col_index[guard.col], guard.row) {
                None => GuardMove::Exit(guard.with_row(0)),
                Some(obstacle_row) => GuardMove::To(guard.move_to_row_and_turn(obstacle_row + 1)),
            },
            Direction::Down => match find_smallest_above(&self.col_index[guard.col], guard.row) {
                None => GuardMove::Exit(guard.with_row(self.row_index.len())),
                Some(obstacle_row) => GuardMove::To(guard.move_to_row_and_turn(obstacle_row - 1)),
            },
            Direction::Left => match find_largest_below(&self.row_index[guard.row], guard.col) {
                None => GuardMove::Exit(guard.with_col(0)),
                Some(obstacle_col) => GuardMove::To(guard.move_to_col_and_turn(obstacle_col + 1)),
            },
            Direction::Right => match find_smallest_above(&self.row_index[guard.row], guard.col) {
                None => GuardMove::Exit(guard.with_col(self.col_index.len())),
                Some(obstacle_col) => GuardMove::To(guard.move_to_col_and_turn(obstacle_col - 1)),
            },
        }
    }
}

fn find_largest_below(a: &Vec<usize>, index: usize) -> Option<usize> {
    match a[..].partition_point(|x| x < &index) {
        0 => None,
        i if i <= a.len() => Some(a[i - 1]),
        _ => unreachable!(),
    }
}

fn find_smallest_above(a: &Vec<usize>, index: usize) -> Option<usize> {
    match a[..].partition_point(|x| x < &index) {
        i if i < a.len() => Some(a[i]),
        _ => None,
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn turn(&self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Right => Direction::Up,
        }
    }
}

#[derive(Debug, PartialEq)]

struct Guard {
    row: usize,
    col: usize,
    direction: Direction,
}

impl Guard {
    fn new(row: usize, col: usize, direction: Direction) -> Self {
        Guard {
            row,
            col,
            direction,
        }
    }

    fn with_col(&self, col: usize) -> Guard {
        Guard {
            col,
            row: self.row,
            direction: self.direction,
        }
    }

    fn with_row(&self, row: usize) -> Guard {
        Guard {
            row,
            col: self.col,
            direction: self.direction,
        }
    }

    fn move_to_row_and_turn(&self, row: usize) -> Guard {
        Guard {
            row,
            col: self.col,
            direction: self.direction.turn(),
        }
    }

    fn move_to_col_and_turn(&self, col: usize) -> Guard {
        Guard {
            col,
            row: self.row,
            direction: self.direction.turn(),
        }
    }
}

#[derive(Debug, PartialEq)]
enum GuardMove {
    To(Guard),
    Exit(Guard),
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_06_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[test]
    fn test_map_from_str() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = Map::from_str(data.as_str()).unwrap();
        assert_eq!(map.row_index[0], vec![4]);
        assert_eq!(map.col_index[1], vec![6]);
        assert_eq!(map.guard.direction, Direction::Up);
    }

    #[rstest]
    #[case::up_and_turn(
        Guard::new(6, 4, Direction::Up),
        GuardMove::To(Guard::new(1, 4, Direction::Right))
    )]
    #[case::up_and_exit(
        Guard::new(6, 5, Direction::Up),
        GuardMove::Exit(Guard::new(0, 5, Direction::Up))
    )]
    fn test_next_pos(#[case] guard: Guard, #[case] expected_move: GuardMove) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = Map::from_str(data.as_str()).unwrap();
        assert_eq!(map.next_guard_position(guard), expected_move);
    }
}
