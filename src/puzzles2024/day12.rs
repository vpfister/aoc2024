use anyhow::Result;
use itertools::repeat_n;
use std::collections::{BTreeMap, BTreeSet};

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let result = Garden::from_str(data).calc_map().area_and_fences();
    Ok(result as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(0_i64)
}

#[derive(Clone)]
struct Garden {
    plots: Vec<char>,
    cols: usize,
}

struct GardenMap {
    garden: Garden,
    fences: Vec<u32>,
    regions: BTreeMap<u32, Region>,
}

#[derive(Debug)]
struct Region {
    locations: BTreeSet<usize>,
    letter: char,
}

impl Region {
    fn extend_to_neighbours(&mut self, garden: &Garden, visited: BTreeSet<&usize>) -> Vec<usize> {
        let mut stack = BTreeSet::<usize>::from_iter(self.locations.iter().cloned());
        let mut others = BTreeSet::<usize>::new();
        while let Some(loc) = stack.pop_first() {
            // println!("      ---------------------------------- stack     = [{loc}] {stack:?}");
            // println!("                                         locations = {:?}", self.locations);
            // println!("                                         visited   = {:?}", visited);
            // println!("                                         others    = {:?}", others);
            if garden.plots[loc] == self.letter {
                self.locations.insert(loc);
                let new_locs = garden
                    .neighbours(loc)
                    .into_iter()
                    .filter(|loc| !self.locations.contains(loc));
                // println!("      + {:?}", new_locs.clone().collect::<BTreeSet<_>>());
                stack.extend(new_locs);
            } else {
                // println!("      - {{{loc}}}");
                if !visited.contains(&loc) {
                    others.insert(loc);
                }
            }
        }
        others.into_iter().collect::<Vec<_>>()
    }

    fn area_and_fences(&self, fences: &Vec<u32>) -> (u32, u32) {
        let area = self.locations.len() as u32;
        let fences = self.locations.iter().map(|loc| fences[*loc]).sum::<u32>();
        (area, fences)
    }
}

impl Garden {
    fn from_str(s: &str) -> Garden {
        let lines = s.trim().lines();
        let cols = lines.clone().next().unwrap_or_else(|| s.trim()).len();
        let plots = lines
            .flat_map(|line| line.trim().chars())
            .map(|c| c.into())
            .collect::<Vec<_>>();
        Garden { cols, plots }
    }

    fn coord(&self, i: usize) -> (usize, usize) {
        (i / self.cols, i % self.cols)
    }

    fn loc(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    fn plot_at(&self, row: usize, col: usize) -> &char {
        &self.plots[self.loc(row, col)]
    }

    fn neighbours(&self, loc: usize) -> Vec<usize> {
        let c = self.cols as i32;
        [1, c, -1, -c]
            .iter()
            .filter_map(|d| {
                let (r0, c0) = self.coord(loc);
                let new_loc = (loc as i32) + d;
                if new_loc >= 0 && new_loc < self.plots.len() as i32 {
                    let new_loc = new_loc as usize;
                    let (r1, c1) = self.coord(new_loc);
                    if (r1 == r0) ^ (c1 == c0) {
                        return Some(new_loc);
                    }
                }
                None
            })
            .collect()
    }

    fn calc_map(self) -> GardenMap {
        let mut index: BTreeMap<usize, u32> = BTreeMap::new();
        let mut regions: BTreeMap<u32, Region> = BTreeMap::new();
        let mut stack = BTreeSet::<usize>::from([0]);
        let mut count: u32 = 0;

        while let Some(loc) = stack.pop_first() {
            // println!("====================================");
            // println!("stack={stack:?}");

            // skip if already set to a region
            if let Some(_) = index.get(&loc) {
                continue;
            }

            // add region, add loc to region, and extend region to the neighbours
            // the locs found in the process that do noy belong in the region
            // are kept in the `not_in_region` vec
            let region_id = count;
            let letter = self.plots[loc];
            count += 1;
            index.insert(loc, count);
            let region = regions
                .entry(region_id)
                .and_modify(|region| {
                    // println!("   -> extend region {region_id} to {loc}");
                    region.locations.insert(loc);
                })
                .or_insert_with(|| {
                    // println!("   -> create region {region_id} for {loc} with letter '{letter}'");
                    Region {
                        letter,
                        locations: BTreeSet::from([loc]),
                    }
                });
            // println!("      -> region= {:?}", region.locations);

            // add the new-found locs to the stack if they are not indexed elsewhere
            let visited = index.keys().into_iter().collect::<BTreeSet<_>>();
            let not_in_region = region
                .extend_to_neighbours(&self, visited)
                .into_iter()
                .filter(|loc| !index.contains_key(loc) && !region.locations.contains(loc));
            // println!(
            //     "      -> others: {:?}",
            //     not_in_region.clone().collect::<Vec<_>>()
            // );
            stack.extend(not_in_region);

            // update index with locations of the region
            for loc in &region.locations {
                index.insert(*loc, region_id);
            }
        }

        // compute fences
        let mut fences = Vec::<u32>::from_iter(repeat_n(0, self.plots.len()));
        for loc in 0..self.plots.len() {
            let (row, col) = self.coord(loc);
            if row == 0 {
                fences[self.loc(row, col)] += 1;
            } else if self.plot_at(row - 1, col) != self.plot_at(row, col) {
                fences[self.loc(row, col)] += 1;
                fences[self.loc(row - 1, col)] += 1;
            }
            if col == 0 {
                fences[self.loc(row, col)] += 1;
            } else if self.plot_at(row, col - 1) != self.plot_at(row, col) {
                fences[self.loc(row, col)] += 1;
                fences[self.loc(row, col - 1)] += 1;
            }
            if row == self.plots.len() / self.cols - 1 {
                fences[self.loc(row, col)] += 1;
            }
            if col == self.cols - 1 {
                fences[self.loc(row, col)] += 1;
            }
        }

        GardenMap {
            garden: self,
            fences,
            regions,
        }
    }
}

impl GardenMap {
    fn area_and_fences(&self) -> u32 {
        self.regions
            .values()
            .map(|region| {
                let (area, fences) = region.area_and_fences(&self.fences);
                area * fences
            })
            .sum::<u32>()
    }
}


//=====================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;
    use rstest_reuse::*;

    #[rstest]
    fn test(data: String) {
        assert_eq!(solve(&data).unwrap(), 1930);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 0);
    }

    //============================================================= iternal

    #[rstest]
    fn test_parse_grid(data: String) {
        let garden = Garden::from_str(&data);
        assert_eq!(garden.cols, 10);
        assert_eq!(garden.plots[11], 'R');
    }

    #[rstest]
    fn test_garden_map_letters(garden_map: GardenMap) {
        assert!(garden_map.regions.values().all(|region| {
            region
                .locations
                .iter()
                .all(|loc| garden_map.garden.plots[*loc] == region.letter)
        }));
    }

    #[template]
    #[rstest]
    #[case::region_0_r(0, 'R', vec![0, 1, 2, 3, 10, 11, 12, 13, 22, 23, 24, 32], 12, 18)]
    #[case::region_1_i(1, 'I', vec![4, 5, 14, 15], 4, 8)]
    #[case::region_2_c(2, 'C', vec![6, 7, 16, 17, 18, 25, 26, 33, 34, 35, 44, 54, 55, 65], 14, 28)]
    #[case::region_3_f(3, 'F', vec![8, 9, 19, 27, 28, 29, 37, 38, 39, 48], 10, 18)]
    #[case::region_4_v(4, 'V', vec![20, 21, 30, 31, 40, 41, 42, 43, 50, 51, 53, 60, 61], 13, 20)]
    #[case::region_5_j(5, 'J', vec![36, 45, 46, 56, 57, 66, 67, 76, 77, 86, 96], 11, 20)]
    #[case::region_6_c(6, 'C', vec![47], 1, 4)]
    #[case::region_7_e(7, 'E', vec![49, 58, 59, 68, 69, 78, 79, 87, 88, 89, 97, 98, 99], 13, 18)]
    #[case::region_8_e(8, 'I', vec![52, 62, 63, 64, 71, 72, 73, 74, 75, 81, 82, 83, 85, 93], 14, 22)]
    #[case::region_9_e(9, 'M', vec![70, 80, 90, 91, 92], 5, 12)]
    #[case::region_10_e(10, 'S', vec![84, 94, 95], 3, 8)]
    fn regions(
        #[case] id_region: u32,
        #[case] expected_letter: char,
        #[case] expected_locations: Vec<usize>,
        #[case] _area: u32,
        #[case] _fences: u32,
    ) {}

    #[apply(regions)]
    fn test_garden_map_regions(
        #[case] id_region: u32,
        #[case] expected_letter: char,
        #[case] expected_locations: Vec<usize>,
        #[case] _area: u32,
        #[case] _fences: u32,
        garden_map: GardenMap,
    ) {
        let region = garden_map.regions.get(&id_region).unwrap();
        assert_eq!(region.letter, expected_letter, "Region: {region:?}");
        let actual = region.locations.iter().cloned().collect::<Vec<_>>();
        assert_eq!(actual, expected_locations);
    }

    #[apply(regions)]
    fn test_region_area_and_fences(
        #[case] id_region: u32,
        #[case] _expected_letter: char,
        #[case] _expected_locations: Vec<usize>,
        #[case] expected_area: u32,
        #[case] expected_fences: u32,
        garden_map: GardenMap,
    ) {
        let (area, fences) = garden_map
            .regions
            .get(&id_region)
            .unwrap()
            .area_and_fences(&garden_map.fences);
        assert_eq!(area, expected_area, "area");
        assert_eq!(fences, expected_fences, "fences");
    }


    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_12_test_input.txt").unwrap()
    }

    #[fixture]
    fn data_a() -> String {
        fs::read_to_string("data/year_2024/day_12_test_input_a.txt").unwrap()
    }

    #[fixture]
    fn garden(data: String) -> Garden {
        Garden::from_str(&data)
    }

    #[fixture]
    fn garden_map(garden: Garden) -> GardenMap {
        garden.clone().calc_map()
    }
}
