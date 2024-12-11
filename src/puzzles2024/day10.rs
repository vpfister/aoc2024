use anyhow::{Context, Result};
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let map = Map::from_str(data)?;
    let trails = TrailGraph::from_map(&map)?;
    let result = trails.sum_scores();
    Ok(result as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(0_i64)
}

//=====================================================

struct Map {
    cols: usize,
    heights: Vec<u32>,
}

impl Map {
    fn from_str(s: &str) -> Result<Map> {
        let lines = s.lines().map(|line| line.trim());
        let cols = lines
            .clone()
            .next()
            .with_context(|| "map need at least 1 row")?
            .len();
        let heights = lines
            .clone()
            .join("")
            .chars()
            .map(|c| c.to_digit(10).unwrap_or(1000))
            .collect::<Vec<u32>>();
        Ok(Map { cols, heights })
    }

    fn loc(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    fn coord(&self, loc: usize) -> (usize, usize) {
        (loc / self.cols, loc % self.cols)
    }

    fn as_neighbour_loc(&self, loc: usize, shift: i32) -> Option<usize> {
        let new = shift + loc as i32;
        if new < 0 || new >= self.heights.len() as i32 {
            return None;
        }
        let new = new as usize;
        let (old_row, old_col) = self.coord(loc);
        let (new_row, new_col) = self.coord(new);
        if ((old_row == new_row) && (old_col != new_col)) || ((old_row != new_row) && (old_col== new_col)) {
            return Some(new);
        }
        None
    }

    fn neighbours(&self, loc: usize, h: u32) -> Vec<usize> {
        [-(self.cols as i32), -1_i32, 1_i32, self.cols as i32]
            .iter()
            .filter_map(|shift| {
                if let Some(new_loc) = self.as_neighbour_loc(loc, *shift) {
                    if self.heights[new_loc] == h {
                        return Some(new_loc);
                    }
                }
                None
            })
            .collect::<Vec<_>>()
    }
}

struct TrailGraph {
    ends_reachable_from: HashMap<usize, HashSet<usize>>,
    index: HashMap<u32, HashSet<usize>>,
}

impl TrailGraph {
    fn from_map(map: &Map) -> Result<Self> {
        let reachable_from: HashMap<usize, HashSet<usize>> = HashMap::new();
        let index = map
            .heights
            .iter()
            .cloned()
            .enumerate()
            .into_group_map_by(|(_, height)| *height)
            .iter()
            .map(|(h, v)| (*h, HashSet::from_iter(v.iter().map(|(loc, _)| *loc))))
            .collect::<HashMap<u32, HashSet<usize>>>();
        let mut trails = TrailGraph {
            ends_reachable_from: reachable_from,
            index,
        };
        trails.scan(map)?;
        Ok(trails)
    }

    fn scan(&mut self, map: &Map) -> Result<()> {
        for end in self.index.get(&9).unwrap() {
            self.ends_reachable_from.insert(*end, HashSet::from([*end]));
        }

        for h in (1..=9).rev() {
            let destinations = self.index.get(&h).unwrap();
            for dest in destinations {
                let ends_for_dest = self.ends_reachable_from.get(dest).and_then(|d_ends| {
                    Some(d_ends.iter().map(|end| end.clone()).collect::<Vec<_>>())
                });
                if let Some(ends_for_dest) = ends_for_dest {
                    for src in map.neighbours(*dest, h - 1) {
                        self.ends_reachable_from
                            .entry(src)
                            .and_modify(|ends_for_src| {
                                ends_for_src.extend(&ends_for_dest);
                            })
                            .or_insert_with(|| HashSet::from_iter(ends_for_dest.iter().cloned()));
                    }
                }
            }
        }
        Ok(())
    }

    fn sum_scores(&self) -> usize {
        self.index
            .get(&0)
            .unwrap()
            .iter()
            .map(|loc| self.ends_reachable_from.get(&loc).unwrap().len())
            .sum::<usize>()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_10_test_input.txt";
    static INPUT_FILE: &'static str = "data/year_2024/day_10_input.txt";

    #[rstest]
    fn test(data: String) {
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 36);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    //===================================================================

    #[rstest]
    #[case(1, 4, 9)]
    #[case(8, 51, 4)]
    #[case(12, 31, 0)]
    #[case(51, 51, 2)]
    fn test_map_from_str(#[case] row: usize, #[case] col: usize, #[case] expected_height: u32) {
        let data = fs::read_to_string(INPUT_FILE).unwrap();
        let map = Map::from_str(&data).unwrap();
        let loc = map.loc(row, col);
        assert_eq!(map.heights[loc], expected_height);
    }

    #[rstest]
    #[case(0, 1, 8, vec![(0, 0), (1, 1),])]
    #[case(3, 2, 4, vec![(2, 2), (3, 3), ])]
    fn test_neighbours(
        #[case] row: usize,
        #[case] col: usize,
        #[case] h: u32,
        #[case] expected: Vec<(usize, usize)>,
        map: Map,
    ) {
        assert_eq!(
            map.neighbours(map.loc(row, col), h),
            expected
                .iter()
                .map(|(r, c)| map.loc(*r, *c))
                .collect::<Vec<_>>()
        )
    }

    #[rstest]
    #[case::case_1(
        0,
        2,
        vec![(0, 1),(3, 0), (4, 5), (3, 4), (5, 4)]
    )]
    fn test_trail_scan(
        #[case] row: usize,
        #[case] col: usize,
        #[case] expected: Vec<(usize, usize)>,
        map: Map,
    ) {
        let trails = TrailGraph::from_map(&map).unwrap();
        let loc = map.loc(row, col);
        let actual = trails.ends_reachable_from.get(&loc).unwrap();
        let expected: HashSet<usize> = expected
            .iter()
            .map(|(row, col)| map.loc(*row, *col))
            .collect::<HashSet<_>>();
        assert_eq!(actual.len(), expected.len());
        assert!(actual.is_superset(&expected));
        assert!(expected.is_superset(&actual));
    }

    #[rstest]
    #[case::top_left_8_has_1(0, 0, 1)]
    #[case::bottom_left_0(7, 1, 5)]
    #[case::case_1(0, 2, 5)]
    #[case::case_2(0, 4, 6)]
    #[case::case_3(2, 4, 5)]
    #[case::case_4(4, 6, 3)]
    #[case::case_5(5, 2, 1)]
    #[case::case_6(5, 5, 3)]
    #[case::case_7(6, 0, 5)]
    #[case::case_8(6, 6, 3)]
    #[case::case_8(7, 1, 5)]
    fn test_trail_scan_count(
        #[case] row: usize,
        #[case] col: usize,
        #[case] expected: usize,
        map: Map,
    ) {
        let actual = TrailGraph::from_map(&map).unwrap();
        let loc = map.loc(row, col);
        assert_eq!(
            actual.ends_reachable_from.get(&loc).unwrap().len(),
            expected
        );
    }

    #[test]
    fn test_part1_case1() {
        let data = "...0...
...1...
...2...
6543456
7.....7
8.....8
9.....9";
        let actual = TrailGraph::from_map(&Map::from_str(data).unwrap())
            .unwrap()
            .sum_scores();
        assert_eq!(actual, 2);
    }

    #[test]
    fn test_part1_case2() {
        let data = "..90..9
...1.98
...2..7
6543456
765.987
876....
987....
";
        let actual = TrailGraph::from_map(&Map::from_str(data).unwrap())
            .unwrap()
            .sum_scores();
        assert_eq!(actual, 4);
    }

    #[test]
    fn test_part1_case3() {
        let data = "10..9..
2...8..
3...7..
4567654
...8..3
...9..2
.....01
";
        let actual = TrailGraph::from_map(&Map::from_str(data).unwrap())
            .unwrap()
            .sum_scores();
        assert_eq!(actual, 3);
    }

    //===================================================================

    #[fixture]
    fn data() -> String {
        fs::read_to_string(TEST_FILE).unwrap()
    }

    #[fixture]
    fn map(data: String) -> Map {
        Map::from_str(&data).unwrap()
    }
}
