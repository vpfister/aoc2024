use anyhow::Result;
use itertools::Itertools;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    Ok(Map::parse(data).count_antinodes() as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(Map::parse(data).count_antinodes_with_interferences() as i64)
}

struct Map {
    row_count: usize,
    col_count: usize,
    frequencies: HashMap<char, Rc<RefCell<Vec<(usize, usize)>>>>,
}
impl Map {
    fn parse(s: &str) -> Map {
        let row_count = s.lines().count();
        let col_count = s.lines().take(1).map(|line| line.len()).next().unwrap();
        let mut frequencies: HashMap<char, Rc<RefCell<Vec<(usize, usize)>>>> = HashMap::new();

        for (row, line) in s.lines().enumerate() {
            for (col, c) in line.char_indices() {
                if c.is_ascii_alphanumeric() {
                    match frequencies.get(&c) {
                        None => {
                            frequencies.insert(c, Rc::new(RefCell::new(vec![(row, col)])));
                        }
                        Some(locations) => {
                            locations.borrow_mut().deref_mut().push((row, col));
                        }
                    }
                }
            }
        }
        Map {
            row_count,
            col_count,
            frequencies,
        }
    }

    fn count_antinodes(&self) -> usize {
        let mut antinodes = HashSet::<(usize, usize)>::new();
        for (_, locations) in self.frequencies.iter() {
            for places in locations.borrow().deref().iter().combinations(2) {
                let loc0 = *places[0];
                let loc1 = *places[1];

                for k in &[-1, 2] {
                    let antinode_row = (1 - k) * loc0.0 as i32 + k * loc1.0 as i32;
                    let antinode_col = (1 - k) * loc0.1 as i32 + k * loc1.1 as i32;
                    if self.is_in_map(antinode_row, antinode_col) {
                        let antinode_row = antinode_row as usize;
                        let antinode_col = antinode_col as usize;
                        antinodes.insert((antinode_row, antinode_col));
                    }
                }
            }
        }
        antinodes.len()
    }

    fn count_antinodes_with_interferences(&self) -> usize {
        let mut antinodes = HashSet::<(usize, usize)>::new();
        for (_, locations) in self.frequencies.iter() {
            for places in locations.borrow().deref().iter().combinations(2) {
                let loc0 = *places[0];
                let loc1 = *places[1];
                self.search_one_side(&mut antinodes, loc0, loc1, 1, 1);
                self.search_one_side(&mut antinodes, loc0, loc1, 0, -1);
            }
        }
        antinodes.len()
    }

    fn search_one_side(
        &self,
        antinodes: &mut HashSet<(usize, usize)>,
        loc0: (usize, usize),
        loc1: (usize, usize),
        start: i32,
        sign: i32,
    ) {
        for k in start..100000 {
            let antinode_row = (1 - k * sign) * loc0.0 as i32 + k * sign * loc1.0 as i32;
            let antinode_col = (1 - k * sign) * loc0.1 as i32 + k * sign * loc1.1 as i32;
            if self.is_in_map(antinode_row, antinode_col) {
                let antinode_row = antinode_row as usize;
                let antinode_col = antinode_col as usize;
                antinodes.insert((antinode_row, antinode_col));
            } else {
                break;
            }
        }
    }

    fn is_in_map(&self, row: i32, col: i32) -> bool {
        row >= 0 && col >= 0 && row < (self.row_count as i32) && col < (self.col_count as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::ops::Deref;

    static TEST_FILE: &'static str = "data/year_2024/day_08_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 14);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 34);
    }

    #[test]
    fn test_map_parse() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = Map::parse(data.as_str());
        assert_eq!(map.col_count, 12);
        assert_eq!(map.row_count, 12);
        assert_eq!(map.frequencies.len(), 2);
        let freq = map.frequencies.get(&'0').unwrap().borrow();
        assert_eq!(freq.deref(), &vec![(1, 8), (2, 5), (3, 7), (4, 4)]);
        let freq = map.frequencies.get(&'A').unwrap().borrow();
        assert_eq!(freq.deref(), &vec![(5, 6), (8, 8), (9, 9)]);
    }
}
