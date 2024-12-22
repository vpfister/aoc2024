use anyhow::{anyhow, Result};
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet};

pub fn solve(data: &str) -> Result<String> {
    let map = Map::from_str(data)?;
    let count = count_cheats_above(&map, 100)?;
    Ok(format!("{count}"))
}

pub fn solve2(data: &str) -> Result<String> {
    let map = Map::from_str(data)?;
    let count = count_cheats_above_part2(&map, 100, 20)?;
    Ok(format!("{count}"))
}

//=====================================================

struct Map {
    walls: BTreeSet<usize>,
    cols: usize,
    start: usize,
    end: usize,
    size: usize,
}

impl Map {
    fn from_str(s: &str) -> Result<Map> {
        let cols = s
            .lines()
            .map(|line| line.trim().len())
            .next()
            .ok_or(anyhow!("empty data"))?;
        let mut walls = BTreeSet::<usize>::new();
        let mut start = Option::<usize>::None;
        let mut end = Option::<usize>::None;
        for (i, c) in s.lines().map(|line| line.trim()).join("").char_indices() {
            match c {
                '#' => {
                    walls.insert(i);
                }
                'S' => start = Some(i),
                'E' => end = Some(i),
                '.' => {}
                _ => return Err(anyhow!("invalid char '{c}' at position {i}")),
            }
        }
        let size = *walls.iter().max().unwrap();
        Ok(Map {
            walls,
            cols,
            start: start.ok_or(anyhow!("Start not found"))?,
            end: end.ok_or(anyhow!("End not found"))?,
            size,
        })
    }

    fn find_cheats(&self) -> Vec<(usize, usize, usize)> {
        let i_start = self.cols + 1;
        let i_end = self.size - self.cols - 3;
        let row_cheats = (i_start..i_end)
            .filter(|i| i / self.cols == (i + 2) / self.cols)
            .filter(|i| {
                !self.walls.contains(i)
                    && self.walls.contains(&(*i + 1))
                    && !self.walls.contains(&(*i + 2))
            })
            .map(|i| (i, i + 1, i + 2));
        let i_end = self.size - 3 * self.cols - 1;
        let col_cheats = (i_start..i_end)
            .filter(|i| i + 2 * self.cols < self.size)
            .filter(|i| {
                !self.walls.contains(i)
                    && self.walls.contains(&(*i + self.cols))
                    && !self.walls.contains(&(*i + 2 * self.cols))
            })
            .map(|i| (i, i + self.cols, i + 2 * self.cols));
        Iterator::chain(row_cheats, col_cheats).collect::<Vec<_>>()
    }

    fn find_path(&self) -> Result<Vec<usize>> {
        let n = self.size - self.walls.len();
        let mut path = Vec::<usize>::with_capacity(n);
        path.push(self.start);
        let mut n: usize = 1;
        while path[n - 1] != self.end {
            let loc = path[n - 1];
            let new_loc = self
                .neighbours(loc)
                .into_iter()
                .filter(|new_loc| n < 2 || *new_loc != path[n - 2])
                .next()
                .ok_or(anyhow!("no path to end"))?;
            path.push(new_loc);
            n += 1;
            if n >= self.size {
                panic!("inf loop !!!")
            }
        }
        Ok(path)
    }

    fn neighbours(&self, loc: usize) -> Vec<usize> {
        [-(self.cols as i32), 1, self.cols as i32, -1]
            .into_iter()
            .filter(|d| d + (loc as i32) > 0)
            .map(|d| (loc as i32 + d) as usize)
            .filter(|new_loc| {
                let same_row = (new_loc / self.cols) == (loc / self.cols);
                let same_col = (new_loc % self.cols) == (loc % self.cols);
                same_row ^ same_col
            })
            .filter(|new_loc| !self.walls.contains(new_loc))
            .collect::<Vec<_>>()
    }
}

fn count_cheats_above(map: &Map, threshold: usize) -> Result<usize> {
    let path_index = map
        .find_path()?
        .iter()
        .enumerate()
        .map(|(i, loc)| (*loc, i))
        .collect::<BTreeMap<usize, usize>>();
    let count = map
        .find_cheats()
        .iter()
        .map(|(i0, _, i1)| {
            let v0 = *path_index.get(i0).unwrap();
            let v1 = *path_index.get(i1).unwrap();
            v0.abs_diff(v1) - 2
        })
        .filter(|gain| *gain >= threshold)
        .count();
    Ok(count)
}

fn count_cheats_above_part2(map: &Map, threshold: usize, length: usize) -> Result<usize> {
    let path = map.find_path()?;
    let n = path.len();

    let count = (0..n - 1)
        .flat_map(|ref i0| {
            (i0 + 2..n)
                .filter_map(|ref i1| {
                    let loc0 = path[*i0];
                    let loc1 = path[*i1];
                    let col_diff = (loc0 % map.cols).abs_diff(loc1 % map.cols);
                    let row_diff = (loc0 / map.cols).abs_diff(loc1 / map.cols);
                    let distance = col_diff + row_diff;
                    if distance <= length {
                        if i1 - i0 > distance {
                            return Some(*i1 - *i0 - distance);
                        }
                    }
                    None
                })
                .collect::<Vec<_>>()
        })
        .filter(|gain| *gain >= threshold)
        .count();
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "0");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "0");
    }

    //============================================================= iternal

    #[rstest]
    fn test_from_str(data: String) {
        let map = Map::from_str(&data).unwrap();
        assert_eq!(map.cols, 15);
        assert_eq!(map.start, 46);
        assert_eq!(map.end, 110);
        assert!(map.walls.contains(&15));
        assert!(!map.walls.contains(&16));
    }

    #[rstest]
    #[case(22, 23, 24)]
    #[case(114, 115, 116)]
    fn test_find_cheats(
        #[case] cheat_prev: usize,
        #[case] cheat_start: usize,
        #[case] cheat_end: usize,
        map: Map,
    ) {
        let cheats = map.find_cheats();
        assert!(cheats.contains(&(cheat_prev, cheat_start, cheat_end)));
    }

    #[rstest]
    #[case::start(46)]
    #[case::end(110)]
    fn test_find_path(#[case] loc: usize, map: Map) {
        let path = map.find_path().unwrap();
        assert!(path.contains(&loc));
    }

    #[rstest]
    #[case(60, 1)]
    #[case(39, 2)]
    #[case(38, 3)]
    #[case(36, 4)]
    #[case(20, 5)]
    #[case(12, 8)]
    #[case(10, 10)]
    #[case(8, 14)]
    #[case(6, 16)]
    #[case(2, 44)]
    fn test_count_cheats_above(#[case] threshold: usize, #[case] expected: usize, map: Map) {
        assert_eq!(count_cheats_above(&map, threshold).unwrap(), expected);
        assert_eq!(
            count_cheats_above_part2(&map, threshold, 2).unwrap(),
            expected
        );
    }

    #[rstest]
    #[case(76, 3)]
    #[case(74, 7)]
    #[case(72, 29)]
    #[case(70, 41)]
    fn test_count_cheats_above_part2(#[case] threshold: usize, #[case] expected: usize, map: Map) {
        assert_eq!(
            count_cheats_above_part2(&map, threshold, 20).unwrap(),
            expected
        );
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_20_test_input.txt").unwrap()
    }

    #[fixture]
    fn map(data: String) -> Map {
        Map::from_str(&data).unwrap()
    }
}
