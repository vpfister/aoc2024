use anyhow::{anyhow, Result};
use std::collections::BTreeSet;

pub fn solve(data: &str) -> Result<i32> {
    let (map, guard) = parse_map(data)?;
    let mut pos: Position = guard;
    let mut visited = BTreeSet::<Location>::new();
    loop {
        let segment = map.forward(pos);
        visited.extend(segment.visited);
        pos = segment.end;
        if segment.is_exit {
            break;
        }
    }
    Ok(visited.len() as i32)
}

pub fn solve2(data: &str) -> Result<i32> {
    let (map, guard) = parse_map(data)?;
    let mut pos: Position = guard;
    let mut visited = BTreeSet::<Location>::new();
    let mut segments = Vec::<Segment>::new();
    let mut obstacles = BTreeSet::<Location>::new();
    loop {
        let segment = map.forward(pos);
        pos = segment.end;
        if segment.is_exit {
            break;
        }
        segments.push(segment);
        let n = segments.len();
        for look_back in (2..=n).step_by(4) {
            // println!("*** search loop: segments[{}..<{}]", n - look_back, n);
            if let Some(obstacle) = map.find_obstacle_for_loop(&segments[(n - look_back)..n]) {
                if obstacle != guard.loc && !visited.contains(&obstacle) {
                    obstacles.insert(obstacle);
                }
            }
        }
        visited.extend(&segments[n - 1].visited);
    }
    Ok(obstacles.len() as i32)
}

struct Map {
    obstacle_row_in_col: Vec<Vec<usize>>, // col index
    obstacle_col_in_row: Vec<Vec<usize>>, // row index
}

impl Map {}

impl Map {
    fn row_count(&self) -> usize {
        self.obstacle_col_in_row.len()
    }

    fn col_count(&self) -> usize {
        self.obstacle_row_in_col.len()
    }

    fn forward(&self, pos: Position) -> Segment {
        let mut is_exit = false;
        let mut end_col = pos.loc.col;
        let mut end_row = pos.loc.row;
        let mut end_dir = pos.dir.clone();
        let visited: BTreeSet<Location>;

        match &pos.dir {
            Direction::Up => {
                match find_largest_below(&self.obstacle_row_in_col[pos.loc.col], pos.loc.row) {
                    None => {
                        is_exit = true;
                        end_row = 0;
                    }
                    Some(obstacle_row) => {
                        end_row = obstacle_row + 1;
                        end_dir = pos.dir.turn();
                    }
                }
                visited = BTreeSet::from_iter(
                    (end_row..=pos.loc.row).map(|row| Location::new(row, pos.loc.col)),
                );
            }
            Direction::Down => {
                match find_smallest_above(&self.obstacle_row_in_col[pos.loc.col], pos.loc.row) {
                    None => {
                        is_exit = true;
                        end_row = self.row_count() - 1;
                    }
                    Some(obstacle_row) => {
                        end_row = obstacle_row - 1;
                        end_dir = pos.dir.turn();
                    }
                }
                visited = BTreeSet::from_iter(
                    (pos.loc.row..=end_row).map(|row| Location::new(row, pos.loc.col)),
                );
            }
            Direction::Left => {
                match find_largest_below(&self.obstacle_col_in_row[pos.loc.row], pos.loc.col) {
                    None => {
                        is_exit = true;
                        end_col = 0;
                    }
                    Some(obstacle_col) => {
                        end_col = obstacle_col + 1;
                        end_dir = pos.dir.turn();
                    }
                }
                visited = BTreeSet::from_iter(
                    (end_col..=pos.loc.col).map(|col| Location::new(pos.loc.row, col)),
                );
            }
            Direction::Right => {
                match find_smallest_above(&self.obstacle_col_in_row[pos.loc.row], pos.loc.col) {
                    None => {
                        is_exit = true;
                        end_col = self.col_count() - 1;
                    }
                    Some(obstacle_col) => {
                        end_col = obstacle_col - 1;
                        end_dir = pos.dir.turn();
                    }
                }
                visited = BTreeSet::from_iter(
                    (pos.loc.col..=end_col).map(|col| Location::new(pos.loc.row, col)),
                );
            }
        }
        Segment {
            start: pos.clone(),
            end: Position::new(end_row, end_col, end_dir),
            is_exit,
            visited,
        }
    }

    fn find_obstacle_for_loop(&self, path: &[Segment]) -> Option<Location> {
        let n = path.len();
        let g1 = &path[0].start;
        let g3 = &path[n - 1].end;
        // println!("find_obstacle_for_loop: g1={:?}, g3={:?}", g1, g3);
        let obstacle = match g3.dir.unturn() {
            Direction::Up => {
                let row = g3.loc.row as i32;
                let col = g1.loc.col as i32 + 1;
                let col_max =
                    match find_smallest_above(&self.obstacle_col_in_row[g3.loc.row], g3.loc.col) {
                        None => self.col_count(),
                        Some(value) => value,
                    };
                if col < col_max as i32 {
                    Some(Location::from_tuple(row, col).ok()?)
                } else {
                    // println!("--- ignore ({row}, {col}): col_max={col_max}");
                    None
                }
            }
            Direction::Down => {
                let row = g3.loc.row as i32;
                let col = g1.loc.col as i32 - 1;
                let col_min =
                    match find_largest_below(&self.obstacle_col_in_row[g3.loc.row], g3.loc.col) {
                        None => -1,
                        Some(value) => value as i32,
                    };
                if col > col_min as i32 {
                    Some(Location::from_tuple(row, col).ok()?)
                } else {
                    // println!("--- ignore ({row}, {col}): col_min={col_min}");
                    None
                }
            }
            Direction::Left => {
                let row = g1.loc.row as i32 - 1;
                let col = g3.loc.col as i32;
                let row_min =
                    match find_largest_below(&self.obstacle_row_in_col[g3.loc.col], g3.loc.row) {
                        None => -1,
                        Some(value) => value as i32,
                    };
                if row > row_min as i32 {
                    Some(Location::from_tuple(row, col).ok()?)
                } else {
                    // println!("--- ignore ({row}, {col}): row_min={row_min}");
                    None
                }
            }
            Direction::Right => {
                let row = g1.loc.row as i32 + 1;
                let col = g3.loc.col as i32;
                let row_max =
                    match find_smallest_above(&self.obstacle_row_in_col[g3.loc.col], g3.loc.row) {
                        None => self.row_count(),
                        Some(value) => value,
                    };
                if row < row_max as i32 {
                    Some(Location::from_tuple(row, col).ok()?)
                } else {
                    // println!("--- ignore ({row}, {col}): row_max={row_max}");
                    None
                }
            }
        };
        // if let Some(obstacle) = obstacle {
        //     println!(
        //         "({}, {})-..[{}]..-({}, {}) => ({}, {})",
        //         g1.loc.row, g1.loc.col, n, g3.loc.row, g3.loc.col, obstacle.row, obstacle.col
        //     );
        // }
        obstacle
    }
}

#[derive(Debug, PartialEq, Clone, Copy, Ord, PartialOrd, Eq)]
struct Location {
    row: usize,
    col: usize,
}

impl Location {
    fn from_tuple(row: i32, col: i32) -> Result<Location> {
        let row = usize::try_from(row)?;
        let col = usize::try_from(col)?;
        Ok(Location { row, col })
    }
}

impl Location {
    fn new(row: usize, col: usize) -> Location {
        Location { row, col }
    }

    #[allow(dead_code)]
    /// used only for tests
    fn to(&self, other: &Location) -> Vec<Location> {
        if self.row == other.row && self.col != other.col{
            let i0 = self.col.min(other.col);
            let i1 = self.col.max(other.col);
            (i0..=i1).map(|col| Location::new(self.row, col)).collect::<Vec<_>>()
        } else if self.col == other.col && self.row != other.row {
            let i0 = self.row.min(other.row);
            let i1 = self.row.max(other.row);
            (i0..=i1).map(|row| Location::new(row, self.col)).collect::<Vec<_>>()
        } else {
            panic!("exactly one of row and col must change");
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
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

#[derive(Debug, PartialEq, Clone, Copy)]
struct Position {
    loc: Location,
    dir: Direction,
}

impl Position {
    fn new(row: usize, col: usize, dir: Direction) -> Position {
        Position {
            loc: Location { row, col },
            dir,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Segment {
    start: Position,
    end: Position,
    is_exit: bool,
    visited: BTreeSet<Location>,
}

fn parse_map(data: &str) -> Result<(Map, Position)> {
    let mut row_index: Vec<Vec<usize>> = Vec::new();
    let mut col_index: Vec<Vec<usize>> = Vec::new();
    let mut guard = Option::<Position>::None;

    // count columns and initialize the column index `obstacle_row_in_col`
    let num_cols = data
        .lines()
        .take(1)
        .map(|line| line.trim().len())
        .next()
        .unwrap();
    (0..num_cols).for_each(|_| col_index.push(vec![]));

    // parse the lines
    data.lines()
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
                        '^' => guard = Some(Position::new(row, col, Direction::Up)),
                        '>' => guard = Some(Position::new(row, col, Direction::Right)),
                        '<' => guard = Some(Position::new(row, col, Direction::Left)),
                        'v' => guard = Some(Position::new(row, col, Direction::Down)),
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

    // return map and guard
    match guard {
        None => Err(anyhow!("guard not found")),
        Some(guard) => Ok((
            Map {
                obstacle_row_in_col: col_index,
                obstacle_col_in_row: row_index,
            },
            guard,
        )),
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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::{fixture, rstest};
    use std::fs;
    use itertools::Itertools;

    static TEST_FILE: &'static str = "data/year_2024/day_06_test_input.txt";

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
        assert_eq!(actual, 6);
    }

    #[test]
    fn test_map_from_str() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let (map, guard) = parse_map(data.as_str()).unwrap();
        assert_eq!(map.obstacle_col_in_row[0], vec![4]);
        assert_eq!(map.obstacle_row_in_col[1], vec![6]);
        assert_eq!(guard.dir, Direction::Up);
    }

    #[rstest]
    #[case::move_1(
        Direction::Up, Direction::Right, false,
        &[(6, 4), (5, 4), (4, 4), (3, 4), (2, 4), (1, 4)],
    )]
    #[case::move_2(
        Direction::Right, Direction::Down, false,
        &[(1, 4), (1, 5), (1, 6), (1, 7), (1, 8)])
    ]
    #[case::move_3(
        Direction::Down, Direction::Left, false,
        &[(1, 8), (2, 8), (3, 8), (4, 8), (5, 8), (6, 8)]
    )]
    #[case::up_and_turn(
        Direction::Up, Direction::Right, false,
        &[(6, 4), (5, 4), (4, 4), (3, 4), (2, 4), (1, 4)]
    )]
    #[case::up_and_exit(
        Direction::Up, Direction::Up, true,
        &[(6, 5), (5, 5), (4, 5), (3, 5), (2, 5), (1, 5), (0, 5)]
    )]
    #[case::down_and_turn(
        Direction::Down, Direction::Left, false,
        &[(6, 6), (7, 6), (8, 6)]
    )]
    #[case::down_and_exit(
        Direction::Down, Direction::Down, true,
        &[(6, 4), (7, 4), (8, 4), (9, 4)]
    )]
    #[case::right_and_turn(
        Direction::Right, Direction::Down, false,
        &[(1, 6), (1, 7), (1, 8)]
    )]
    #[case::right_and_exit(
        Direction::Right, Direction::Right, true,
        &[(2, 6), (2, 7), (2, 8), (2, 9)]
    )]
    #[case::left_and_turn(
        Direction::Left, Direction::Up, false,
        &[(6, 4), (6, 3), (6, 2)]
    )]
    #[case::left_and_exit(
        Direction::Left, Direction::Left, true,
        &[(4, 4), (4, 3), (4, 2), (4, 1), (4, 0)]
    )]
    fn test_next_pos(
        #[case] start_dir: Direction,
        #[case] expected_end_dir: Direction,
        #[case] expected_is_exit: bool,
        #[case] visited: &[(usize, usize)],
    ) {
        let start = Position::new(visited[0].0, visited[0].1, start_dir);
        let expected_end = Position::new(
            visited[visited.len() - 1].0,
            visited[visited.len() - 1].1,
            expected_end_dir,
        );
        let visited = BTreeSet::from_iter(visited);

        let data = fs::read_to_string(TEST_FILE).unwrap();
        let (map, _) = parse_map(data.as_str()).unwrap();
        let segment = map.forward(start);

        assert_eq!(segment.start, start, "bad segment start");
        assert_eq!(segment.end, expected_end, "bad segment end");
        assert_eq!(segment.is_exit, expected_is_exit, "bad segment exit status");
        assert_eq!(
            segment.visited.len(),
            visited.len(),
            "bad segment visited length"
        );
        assert!(
            segment
                .visited
                .iter()
                .all(|loc| visited.contains(&(loc.row, loc.col))),
            "bad segment visited locations"
        );
    }

    #[fixture]
    /// successive positions visited during test case 1
    fn positions() -> Vec<Position> {
        vec![
            Position::new(6, 4, Direction::Up),
            Position::new(1, 4, Direction::Right),
            Position::new(1, 8, Direction::Down),
            Position::new(6, 8, Direction::Left),
            Position::new(6, 2, Direction::Up),
            Position::new(4, 2, Direction::Right),
            Position::new(4, 6, Direction::Down),
            Position::new(8, 6, Direction::Left),
            Position::new(8, 1, Direction::Up),
            Position::new(7, 1, Direction::Right),
            Position::new(7, 7, Direction::Down),
        ]
    }

    fn make_segment(positions: &Vec<Position>, i_start: usize, i_end: usize, is_exit: bool) -> Segment {
        let start = positions[i_start].clone();
        let end = positions[i_end].clone();
        let visited = BTreeSet::from_iter(start.loc.to(&end.loc).iter().cloned());
        Segment {
            start,
            end,
            is_exit,
            visited,
        }
    }

    #[fixture]
    fn segments(positions: Vec<Position>) -> Vec<Segment> {
        (0_usize..8_usize)
            .tuple_windows()
            .map(|(i_start, i_end)| make_segment(&positions, i_start, i_end, false))
            .collect::<Vec<_>>()
    }

    #[rstest]
    #[case::segment_0_1(0, 1, None)]
    #[case::segment_1_2(1, 2, Some((6, 3)))]
    #[case::segment_2_3(2, 3, None)]
    #[case::segment_3_4(3, 4, None)]
    #[case::segment_4_5(4, 5, Some((7, 6)))]
    #[case::segment_5_6(5, 6, Some((8, 1)))]
    #[case::segment_1_6(1, 6, Some((8, 3)))]
    fn test_map_find_obstacle_for_loop_1_6(
        #[case] seg_first: usize,
        #[case] seg_last: usize,
        #[case] expected: Option<(usize, usize)>,
        segments: Vec<Segment>,
    ) {
        let path = &segments[seg_first..=seg_last];
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let (map, _) = parse_map(data.as_str()).unwrap();
        let actual = map.find_obstacle_for_loop(path);
        let expected = expected.and_then(|(row, col)| Some(Location::new(row, col)));

        assert_eq!(actual, expected);
    }
}
