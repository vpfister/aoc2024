use anyhow::{anyhow, Result};
use itertools::{repeat_n, Itertools};
use std::collections::BTreeSet;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let (mut warehouse, moves, robot) = read_data(data)?;
    let robot = apply_moves(&mut warehouse, robot, &moves);
    let sum_gps = warehouse.calc_gps_sum();
    Ok(sum_gps as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(0_i64)
}

//=====================================================

fn read_data(s: &str) -> Result<(Warehouse, Vec<Move>, usize)> {
    let (warehouse, robot) = parse_warehouse(s)?;
    let moves = parse_moves(s)?;
    Ok((warehouse, moves, robot))
}

fn parse_warehouse(s: &str) -> Result<(Warehouse, usize)> {
    let lines = s.lines().take_while(|line| line.starts_with('#'));
    let cols = lines.clone().map(|line| line.len()).next().unwrap();
    let mut crates = BTreeSet::new();
    let mut walls = BTreeSet::new();
    let mut robot = None;
    let data = lines.clone().map(|line| line.trim()).join("");
    let data = data.char_indices();
    for (loc, c) in data {
        match c {
            '#' => {
                walls.insert(loc);
            }
            'O' => {
                crates.insert(loc);
            }
            '@' => {
                robot = Some(loc);
            }
            '.' => {}
            _ => return Err(anyhow!("invalid char '{c}'")),
        }
    }
    let size = *walls.last().unwrap() + 1;
    let warehouse = Warehouse {
        cols,
        size,
        crates,
        walls,
    };
    Ok((warehouse, robot.unwrap()))
}

fn parse_moves(s: &str) -> Result<Vec<Move>> {
    s.lines()
        .map(|line| line.trim())
        .skip_while(|line| !line.is_empty())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("")
        .chars()
        .map(|c| Move::from_char(c))
        .collect::<Result<Vec<_>>>()
}

#[derive(Clone)]
struct Warehouse {
    cols: usize,
    size: usize,
    walls: BTreeSet<usize>,
    crates: BTreeSet<usize>,
}

impl Warehouse {
    pub(crate) fn to_str(&self, robot: usize) -> String {
        let mut chars: Vec<char> = Vec::from_iter(repeat_n('.', self.size));
        for loc in &self.walls {
            chars[*loc] = '#';
        }
        for loc in &self.crates {
            chars[*loc] = 'O';
        }
        chars[robot] = '@';
        chars
            .iter()
            .chunks(8)
            .into_iter()
            .map(|c| String::from_iter(c))
            .join("\n")
    }
}

#[derive(Debug, PartialEq)]
enum Move {
    Up,
    Right,
    Down,
    Left,
}

impl Move {
    fn from_char(c: char) -> Result<Move> {
        match c {
            '^' => Ok(Move::Up),
            '>' => Ok(Move::Right),
            'v' => Ok(Move::Down),
            '<' => Ok(Move::Left),
            _ => Err(anyhow!("invalid move: '{c}'")),
        }
    }
}

impl Warehouse {
    fn move_if_possible(&mut self, loc: usize, mv: &Move) -> Option<usize> {
        if let Some(next_loc) = self.loc_after_move(loc, mv) {
            if self.walls.contains(&next_loc) {
                return None;
            }
            if self.crates.contains(&next_loc) {
                if !self.move_if_possible(next_loc, mv).is_some() {
                    return None;
                }
            }
            assert!(!self.crates.contains(&next_loc));
            assert!(!self.walls.contains(&next_loc));
            if self.crates.remove(&loc) {
                self.crates.insert(next_loc);
            }
            Some(next_loc)
        } else {
            None
        }
    }

    fn loc_after_move(&self, loc: usize, mv: &Move) -> Option<usize> {
        match mv {
            Move::Up => self.loc_after_move_row(loc, -(self.cols as i32)),
            Move::Right => self.loc_after_move_col(loc, 1_i32),
            Move::Down => self.loc_after_move_row(loc, self.cols as i32),
            Move::Left => self.loc_after_move_col(loc, -1_i32),
        }
    }

    fn loc_after_move_row(&self, loc: usize, delta: i32) -> Option<usize> {
        let new_loc: i32 = (loc as i32) + delta;
        if new_loc >= 0 && new_loc < (self.size as i32) {
            Some(new_loc as usize)
        } else {
            None
        }
    }

    fn loc_after_move_col(&self, loc: usize, delta: i32) -> Option<usize> {
        let (row, col) = self.coord(loc);
        let new_col: i32 = (col as i32) + delta;
        if new_col >= 0 && new_col < (self.cols as i32) {
            Some(self.loc(row, new_col as usize))
        } else {
            None
        }
    }

    fn loc(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    fn coord(&self, loc: usize) -> (usize, usize) {
        (loc / self.cols, loc % self.cols)
    }

    fn calc_gps_sum(&self) -> usize {
        self.crates
            .iter()
            .map(|loc| {
                let (row, col) = self.coord(*loc);
                row * 100 + col
            })
            .sum::<usize>()
    }
}

fn apply_moves(warehouse: &mut Warehouse, robot: usize, moves: &Vec<Move>) -> usize {
    let mut robot = robot;
    for mv in moves.iter() {
        robot = warehouse.move_if_possible(robot, mv).unwrap_or(robot);
    }
    robot
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test(data: String) {
        assert_eq!(solve(&data).unwrap(), 10092);
    }

    #[rstest]
    fn test_a(data_a: String) {
        assert_eq!(solve(&data_a).unwrap(), 2028);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 0);
    }

    //============================================================= iternal

    #[rstest]
    fn test_parse_warehouse(data: String) {
        let (w, _) = parse_warehouse(&data).unwrap();
        assert_eq!(w.cols, 10);
    }

    #[rstest]
    fn test_parse_warehouse_a(data_a: String) {
        let (w, robot) = parse_warehouse(&data_a).unwrap();
        assert_eq!(robot, 18);
        assert_eq!(w.cols, 8);
        assert!(w.crates.contains(&20));
        assert!(w.walls.contains(&17));
    }

    #[rstest]
    fn test_parse_moves(data_a: String) {
        let moves = parse_moves(&data_a).unwrap();
        assert_eq!(moves.len(), 15);
        assert_eq!(moves[3], Move::Right);
    }

    #[rstest]
    fn test_move_a(data_a: String, data_a_res: Vec<String>) {
        let (mut warehouse, moves, mut robot) = read_data(&data_a).unwrap();
        for (i, mv) in moves.iter().enumerate() {
            // test
            if let Some(new_loc) = warehouse.move_if_possible(robot, mv) {
                robot = new_loc;
            }
            //check
            let (expected_warehouse, expected_robot) = parse_warehouse(&data_a_res[i]).unwrap();
            println!("step {i}");
            println!("actual:\n{}\n", warehouse.to_str(robot));
            println!("expected:\n{}\n", expected_warehouse.to_str(robot));
            assert_eq!(robot, expected_robot);
            assert_eq!(warehouse.crates, expected_warehouse.crates);
        }
    }

    #[rstest]
    fn test_apply_moves(data: String, data_res: String) {
        let (mut warehouse, moves, robot) = read_data(&data).unwrap();
        let actual_robot = apply_moves(&mut warehouse, robot, &moves);
        let (expected_warehouse, expected_robot) = parse_warehouse(&data_res).unwrap();
        assert_eq!(actual_robot, expected_robot);
        assert_eq!(warehouse.crates, expected_warehouse.crates);
    }

    #[rstest]
    fn test_apply_moves_a(data_a: String, data_a_res: Vec<String>) {
        let (mut warehouse, moves, robot) = read_data(&data_a).unwrap();
        let actual_robot = apply_moves(&mut warehouse, robot, &moves);
        let data_expected = data_a_res[data_a_res.len() - 1].as_str();
        let (expected_warehouse, expected_robot) = parse_warehouse(data_expected).unwrap();
        assert_eq!(actual_robot, expected_robot);
        assert_eq!(warehouse.crates, expected_warehouse.crates);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_15_test_input.txt").unwrap()
    }

    #[fixture]
    fn data_res() -> String {
        fs::read_to_string("data/year_2024/day_15_test_output.txt").unwrap()
    }

    #[fixture]
    fn data_a() -> String {
        fs::read_to_string("data/year_2024/day_15_test_input_a.txt").unwrap()
    }

    #[fixture]
    fn data_a_res() -> Vec<String> {
        fs::read_to_string("data/year_2024/day_15_test_output_a.txt")
            .unwrap()
            .lines()
            .chunks(8)
            .into_iter()
            .map(|mut chunk| chunk.join("\n"))
            .collect::<Vec<_>>()
    }

    #[fixture]
    fn parse_warehouse_a(data_a: String) -> (Warehouse, usize) {
        parse_warehouse(&data_a).unwrap()
    }

    #[fixture]
    fn warehouse_a(parse_warehouse_a: (Warehouse, usize)) -> Warehouse {
        parse_warehouse_a.0
    }

    #[fixture]
    fn robot_a(parse_warehouse_a: (Warehouse, usize)) -> usize {
        parse_warehouse_a.1
    }

    #[fixture]
    fn moves_a(data_a: String) -> Vec<Move> {
        parse_moves(&data_a).unwrap()
    }
}
//##########
//#.O.O.OOO#
//#........#
//#OO......#
//#OO@.....#
//#O#.....O#
//#O.....OO#
//#O.....OO#
//#OO....OO#
//##########
//12, 14, 16, 17, 18, 31, 32, 41, 42, 51, 58, 61, 67, 68, 71, 77, 78, 81, 87, 88

// ########
// #....OO#
// ##.....#
// #.....O#
// #.#O@..#
// #...O..#
// #...O..#
// ########
// 13, 14, 30, 35, 44, 54
