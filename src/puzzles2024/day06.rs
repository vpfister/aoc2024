use anyhow::{anyhow, Error, Result};
use itertools::Itertools;
use std::collections::HashSet;
use std::str::FromStr;

pub fn solve(data: &str) -> Result<i32> {
    Ok(Map::from_str(data)?.visit_and_count() as i32)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    let map = Map::from_str(data)?;
    for (_, guard) in map.iter() {}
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
                            '>' => guard = Some(Guard::new(row, col, Direction::Right)),
                            '<' => guard = Some(Guard::new(row, col, Direction::Left)),
                            'v' => guard = Some(Guard::new(row, col, Direction::Down)),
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
    fn next_guard_position(&self, guard: &Guard) -> GuardMove {
        match guard.direction {
            Direction::Up => match find_largest_below(&self.col_index[guard.col], guard.row) {
                None => GuardMove::Exit(guard.with_row(0)),
                Some(obstacle_row) => GuardMove::To(guard.move_to_row_and_turn(obstacle_row + 1)),
            },
            Direction::Down => match find_smallest_above(&self.col_index[guard.col], guard.row) {
                None => GuardMove::Exit(guard.with_row(self.row_index.len() - 1)),
                Some(obstacle_row) => GuardMove::To(guard.move_to_row_and_turn(obstacle_row - 1)),
            },
            Direction::Left => match find_largest_below(&self.row_index[guard.row], guard.col) {
                None => GuardMove::Exit(guard.with_col(0)),
                Some(obstacle_col) => GuardMove::To(guard.move_to_col_and_turn(obstacle_col + 1)),
            },
            Direction::Right => match find_smallest_above(&self.row_index[guard.row], guard.col) {
                None => GuardMove::Exit(guard.with_col(self.col_index.len() - 1)),
                Some(obstacle_col) => GuardMove::To(guard.move_to_col_and_turn(obstacle_col - 1)),
            },
        }
    }

    fn visited_coord_for_move(&self, start: &Guard, end: &Guard) -> HashSet<(usize, usize)> {
        let mut visited = HashSet::new();
        if start.col == end.col {
            let i0 = usize::min(start.row, end.row);
            let i1 = usize::max(start.row, end.row);
            for row in i0..=i1 {
                visited.insert((row, start.col));
            }
        } else if start.row == end.row {
            let i0 = usize::min(start.col, end.col);
            let i1 = usize::max(start.col, end.col);
            for col in i0..=i1 {
                visited.insert((start.row, col));
            }
        }
        visited
    }

    fn iter(&self) -> GuardIter {
        GuardIter::new(self)
    }

    fn num_cols(&self) -> usize {
        self.col_index.len()
    }

    fn num_rows(&self) -> usize {
        self.row_index.len()
    }

    fn would_exit(&self, guard: &Guard) -> bool {
        match guard.direction {
            Direction::Up => guard.row == 0,
            Direction::Down => guard.row == self.num_rows() - 1,
            Direction::Left => guard.col == 0,
            Direction::Right => guard.col == self.num_cols() - 1,
        }
    }

    fn visit_and_count(&self) -> u32 {
        let mut count = 0;
        for (c, _) in self.iter() {
            count = c;
        }
        count
    }
    fn search_loop(&self) -> Vec<(usize, usize)> {
        self.iter()
            .map(|(_, guard)| guard)
            .tuple_windows()
            .filter(|(_, _, guard)| {
                !self.would_exit(guard)
            })
            .filter_map(|(g1, _, g3)| {
                let obstacle = match g3.direction.unturn() {
                    Direction::Up => {
                        let row = g3.row as i32;
                        let col = g1.col as i32 + 1;
                        let col_max = match find_smallest_above(&self.row_index[g3.row], g3.col) {
                            None => self.num_cols(),
                            Some(value) => value,
                        };
                        if col < col_max as i32 {
                            Some((usize::try_from(row).unwrap(), usize::try_from(col).unwrap()))
                        } else {
                            println!("--- ignore ({row}, {col}): col_max={col_max}");
                            None
                        }
                    }
                    Direction::Down => {
                        let row = g3.row as i32;
                        let col = g1.col as i32 - 1;
                        let col_min = match find_largest_below(&self.row_index[g3.row], g3.col) {
                            None => -1,
                            Some(value) => value as i32,
                        };
                        if col > col_min as i32 {
                            Some((usize::try_from(row).unwrap(), usize::try_from(col).unwrap()))
                        } else {
                            println!("--- ignore ({row}, {col}): col_min={col_min}");
                            None
                        }
                    }
                    Direction::Left => {
                        let row = g1.row as i32 - 1;
                        let col = g3.col as i32;
                        let row_min = match find_largest_below(&self.col_index[g3.col], g3.row) {
                            None => -1,
                            Some(value) => value as i32,
                        };
                        if row > row_min as i32 {
                            Some((usize::try_from(row).unwrap(), usize::try_from(col).unwrap()))
                        } else {
                            println!("--- ignore ({row}, {col}): row_min={row_min}");
                            None
                        }
                    }
                    Direction::Right => {
                        let row = g1.row as i32 + 1;
                        let col = g3.col as i32;
                        let row_max = match find_smallest_above(&self.col_index[g3.col], g3.row) {
                            None => self.num_rows(),
                            Some(value) => value,
                        };
                        if row < row_max as i32 {
                            Some((usize::try_from(row).unwrap(), usize::try_from(col).unwrap()))
                        } else {
                            println!("--- ignore ({row}, {col}): row_max={row_max}");
                            None
                        }
                    }
                };
                if let Some((row, col)) = obstacle {
                    if (row == self.guard.row) && (col == self.guard.col) {
                        return None;
                    } else {
                        println!(
                            "({}, {})-(_, _)-({}, {}) => ({}, {})",
                            g1.row, g1.col, g3.row, g3.col, row, col
                        );
                    }
                }
                obstacle
            })
            .collect::<Vec<_>>()
    }
}

struct GuardIter<'a> {
    map: &'a Map,
    guard: Option<Guard>,
    visited: HashSet<(usize, usize)>,
    guard_positions: HashSet<Guard>,
}

impl<'a> GuardIter<'a> {
    fn new(map: &'a Map) -> Self {
        GuardIter {
            map,
            guard: Some(map.guard.clone()),
            visited: HashSet::new(),
            guard_positions: HashSet::from([map.guard.clone()]),
        }
    }
}
impl<'a> Iterator for GuardIter<'a> {
    type Item = (u32, Guard);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(start) = &self.guard {
            let end = self.map.next_guard_position(start);
            match end {
                GuardMove::To(end) => {
                    for coord in self.map.visited_coord_for_move(&start, &end) {
                        self.visited.insert(coord);
                    }
                    if !self.guard_positions.insert(end.clone()) {
                        self.guard.take();
                    } else {
                        self.guard.replace(end.clone());
                    }
                    Some((self.visited.len() as u32, end))
                }
                GuardMove::Exit(end) => {
                    for coord in self.map.visited_coord_for_move(&start, &end) {
                        self.visited.insert(coord);
                    }
                    self.guard.take();
                    Some((self.visited.len() as u32, end))
                }
            }
        } else {
            None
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

#[derive(PartialEq, Eq, Debug, Clone, Copy, Hash)]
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
            Direction::Left => Direction::Up,
            Direction::Right => Direction::Down,
        }
    }

    fn unturn(&self) -> Direction {
        match self {
            Direction::Up => Direction::Left,
            Direction::Down => Direction::Right,
            Direction::Left => Direction::Down,
            Direction::Right => Direction::Up,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]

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
    static TEST_FILE_A: &'static str = "data/year_2024/day_06_test_input_a.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 41);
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
    #[case::move_1(
        Guard::new(6, 4, Direction::Up),
        GuardMove::To(Guard::new(1, 4, Direction::Right))
    )]
    #[case::move_2(
        Guard::new(1, 4, Direction::Right),
        GuardMove::To(Guard::new(1, 8, Direction::Down))
    )]
    #[case::move_2(
        Guard::new(1, 8, Direction::Down),
        GuardMove::To(Guard::new(6, 8, Direction::Left))
    )]
    #[case::up_and_turn(
        Guard::new(6, 4, Direction::Up),
        GuardMove::To(Guard::new(1, 4, Direction::Right))
    )]
    #[case::up_and_exit(
        Guard::new(6, 5, Direction::Up),
        GuardMove::Exit(Guard::new(0, 5, Direction::Up))
    )]
    #[case::down_and_turn(
        Guard::new(6, 6, Direction::Down),
        GuardMove::To(Guard::new(8, 6, Direction::Left))
    )]
    #[case::down_and_exit(
        Guard::new(6, 4, Direction::Down),
        GuardMove::Exit(Guard::new(9, 4, Direction::Down))
    )]
    #[case::right_and_turn(
        Guard::new(1, 6, Direction::Right),
        GuardMove::To(Guard::new(1, 8, Direction::Down))
    )]
    #[case::right_and_exit(
        Guard::new(2, 6, Direction::Right),
        GuardMove::Exit(Guard::new(2, 9, Direction::Right))
    )]
    #[case::left_and_turn(
        Guard::new(6, 4, Direction::Left),
        GuardMove::To(Guard::new(6, 2, Direction::Up))
    )]
    #[case::left_and_exit(
        Guard::new(4, 4, Direction::Left),
        GuardMove::Exit(Guard::new(4, 0, Direction::Left))
    )]
    fn test_next_pos(#[case] guard: Guard, #[case] expected_move: GuardMove) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = Map::from_str(data.as_str()).unwrap();
        assert_eq!(map.next_guard_position(&guard), expected_move);
    }

    #[rstest]
    #[case::up(
        Guard::new(6, 4, Direction::Up),
        Guard::new(1, 4, Direction::Right),
        vec![(6, 4), (5, 4), (4, 4), (3, 4), (2, 4), (1, 4)]
    )]
    #[case::down(
        Guard::new(1, 3, Direction::Down),
        Guard::new(3, 3, Direction::Left),
        vec![(1, 3), (2, 3), (3, 3)]
    )]
    #[case::right(
        Guard::new(3, 2, Direction::Right),
        Guard::new(3, 4, Direction::Right),
        vec![(3, 2), (3, 3), (3, 4)]
    )]
    #[case::left(
        Guard::new(2, 3, Direction::Left),
        Guard::new(2, 1, Direction::Up),
        vec![(2, 3), (2, 2), (2, 1)]
    )]
    fn test_visited_for_move(
        #[case] start: Guard,
        #[case] end: Guard,
        #[case] expected: Vec<(usize, usize)>,
    ) {
        let data = fs::read_to_string(TEST_FILE_A).unwrap();
        let map = Map::from_str(data.as_str()).unwrap();
        let actual = map.visited_coord_for_move(&start, &end);
        assert_eq!(actual, HashSet::from_iter(expected.into_iter()));
    }

    #[test]
    fn test_guard_iter_loop() {
        let data = fs::read_to_string(TEST_FILE_A).unwrap();
        let map = Map::from_str(data.as_str()).unwrap();
        assert_eq!(map.col_index[1], vec![0]);
        let actual = GuardIter::new(&map).collect::<Vec<_>>();
        assert_eq!(actual.len(), 5);
        let sizes = actual.iter().map(|(size, _)| *size).collect::<Vec<_>>();
        assert_eq!(sizes, vec![2, 4, 6, 8, 8]);
    }

    #[test]
    fn test_search_loop() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = Map::from_str(data.as_str()).unwrap();
        let loops = map.search_loop();
        // println!("loops: {:#?}", loops);
        assert_eq!(loops.len(), 6);
        assert!(loops.contains(&(6, 3)));
        assert!(loops.contains(&(7, 6)));
        assert!(loops.contains(&(7, 7)));
        assert!(loops.contains(&(8, 1)));
        assert!(loops.contains(&(8, 3)));
        assert!(loops.contains(&(9, 7)));
    }
}
