use anyhow::Result;
use itertools::repeat_n;
use std::collections::{BTreeMap, BTreeSet};

//=====================================================
//                        solution
//=====================================================

pub fn solve(data: &str) -> Result<i64> {
    let result = Garden::from_str(data).calc_map().area_and_fences();
    Ok(result as i64)
}

pub fn solve2(data: &str) -> Result<i64> {
    let result = Garden::from_str(data).calc_map().area_and_sides();
    Ok(result as i64)
}

//=====================================================
//                   implementation
//=====================================================

/// A garden as read from the input
///
/// represented as a flat vector.
#[derive(Clone)]
struct Garden {
    plots: Vec<char>,
    cols: usize,
}

/// represent a garden with the regions and fences mapped
struct GardenMap {
    garden: Garden,
    fences: Vec<Fence>,
    regions: BTreeMap<u32, Region>,
}

/// represents a single region
#[derive(Debug)]
struct Region {
    locations: BTreeSet<usize>,
    letter: char,
}

impl Region {
    /// extends a region to the neighbours of the existing locations
    ///
    /// The region is typically seeded with its first element, and this method then fills it
    /// with the other acceptable locations.
    /// The locations visited during the search but not included in the region and not
    /// visited before are returned (the `visited` parameter contains the previously visited
    /// locations)
    fn extend_to_neighbours(&mut self, garden: &Garden, visited: BTreeSet<&usize>) -> Vec<usize> {
        let mut stack = BTreeSet::<usize>::from_iter(self.locations.iter().cloned());
        let mut others = BTreeSet::<usize>::new();
        while let Some(loc) = stack.pop_first() {
            if garden.plots[loc] == self.letter {
                self.locations.insert(loc);
                let new_locs = garden
                    .neighbours(loc)
                    .into_iter()
                    .filter(|loc| !self.locations.contains(loc));
                stack.extend(new_locs);
            } else {
                if !visited.contains(&loc) {
                    others.insert(loc);
                }
            }
        }
        others.into_iter().collect::<Vec<_>>()
    }

    /// compute the area and the number of fences of the region, for part 1
    fn area_and_fences(&self, fences: &Vec<Fence>) -> (u32, u32) {
        let area = self.locations.len() as u32;
        let fences = self
            .locations
            .iter()
            .map(|loc| fences[*loc].count())
            .sum::<u32>();
        (area, fences)
    }

    /// compute the area and number of sides of the region, for part 2
    fn area_and_sides(&self, fences: &Vec<Fence>, garden: &Garden) -> (u32, u32) {
        let area = self.locations.len() as u32;
        let sides = self.walk_around(fences, garden);
        (area, sides)
    }

    /// core algorithm for part 2
    ///
    /// this method iterates on the border of the region, as follows:
    /// - it tries to continue the current side: this works if we
    ///     stay in the region, and if the next location also has a fence on the same side
    ///     as the current location
    ///  - if this does not work, we try to turn clockwise in place: this is allowed if the
    ///     current location has a fence on the new side (after the turn)
    ///  - otherwise, we turn anti-clockwise, and move the location to account for the
    ///     "concave" turn
    ///  - if we came back to the initial position, with the same orientation, we stop.
    /// Each time we turn, we count a new side. and return the total count.
    fn walk_around(&self, fences: &Vec<Fence>, garden: &Garden) -> u32 {
        let mut loc = *self.locations.first().unwrap();
        let mut side: Side = fences[loc].first().unwrap();
        let first_loc = loc;
        let first_side = side;

        let mut count: u32 = 0;
        loop {
            match self.follow(loc, side, fences, garden) {
                Some(next_loc) => {
                    loc = next_loc;
                }
                None => {
                    if fences[loc].has(&side.turn_clockwise()) {
                        side = side.turn_clockwise();
                    } else {
                        (side, loc) = side.turn_anti_clockwise(loc, garden);
                    }
                    count += 1;
                }
            }
            if loc == first_loc && side == first_side {
                break;
            }
        }
        count
    }

    /// return the new location if it is possible to follow the current side, or None otherwise
    fn follow(
        &self,
        loc: usize,
        side: Side,
        fences: &Vec<Fence>,
        garden: &Garden,
    ) -> Option<usize> {
        let (row, col) = garden.coord(loc);
        match side {
            Side::Top => self._would_follow(row, col + 1, side, fences, garden),
            Side::Right => self._would_follow(row + 1, col, side, fences, garden),
            Side::Bottom => {
                if col > 0 {
                    self._would_follow(row, col - 1, side, fences, garden)
                } else {
                    None
                }
            }
            Side::Left => {
                if row > 0 {
                    self._would_follow(row - 1, col, side, fences, garden)
                } else {
                    None
                }
            }
        }
    }

    fn _would_follow(
        &self,
        row: usize,
        col: usize,
        side: Side,
        fences: &Vec<Fence>,
        garden: &Garden,
    ) -> Option<usize> {
        let loc = garden.loc(row, col);
        if row < garden.plots.len() / garden.cols
            && col < garden.cols
            && self.locations.contains(&loc)
            && fences[loc].has(&side)
        {
            Some(loc)
        } else {
            None
        }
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

    /// converts from flat index to grif index
    fn coord(&self, i: usize) -> (usize, usize) {
        (i / self.cols, i % self.cols)
    }

    /// convert from grid index to flat index
    fn loc(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    /// access the char at the given grid coordinates
    fn plot_at(&self, row: usize, col: usize) -> &char {
        &self.plots[self.loc(row, col)]
    }

    /// find the neighbours of a given location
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

    /// compute the region and fences for the garden, and return a GardenMap
    fn calc_map(self) -> GardenMap {
        let mut index: BTreeMap<usize, u32> = BTreeMap::new();
        let mut regions: BTreeMap<u32, Region> = BTreeMap::new();
        let mut stack = BTreeSet::<usize>::from([0]);
        let mut count: u32 = 0;

        while let Some(loc) = stack.pop_first() {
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
                    region.locations.insert(loc);
                })
                .or_insert_with(|| Region {
                    letter,
                    locations: BTreeSet::from([loc]),
                });

            // add the new-found locs to the stack if they are not indexed elsewhere
            let visited = index.keys().into_iter().collect::<BTreeSet<_>>();
            let not_in_region = region
                .extend_to_neighbours(&self, visited)
                .into_iter()
                .filter(|loc| !index.contains_key(loc) && !region.locations.contains(loc));
            stack.extend(not_in_region);

            // update index with locations of the region
            for loc in &region.locations {
                index.insert(*loc, region_id);
            }
        }

        // compute fences
        // let mut fences = Vec::<u32>::from_iter(repeat_n(0, self.plots.len()));
        let mut fences = Vec::<Fence>::from_iter(repeat_n(Fence(0), self.plots.len()));
        for loc in 0..self.plots.len() {
            let (row, col) = self.coord(loc);
            if row == 0 {
                fences[self.loc(row, col)].add(Side::Top);
            } else if self.plot_at(row - 1, col) != self.plot_at(row, col) {
                fences[self.loc(row, col)].add(Side::Top);
                fences[self.loc(row - 1, col)].add(Side::Bottom);
            }
            if col == 0 {
                fences[self.loc(row, col)].add(Side::Left);
            } else if self.plot_at(row, col - 1) != self.plot_at(row, col) {
                fences[self.loc(row, col)].add(Side::Left);
                fences[self.loc(row, col - 1)].add(Side::Right);
            }
            if row == self.plots.len() / self.cols - 1 {
                fences[self.loc(row, col)].add(Side::Bottom);
            }
            if col == self.cols - 1 {
                fences[self.loc(row, col)].add(Side::Right);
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

    fn area_and_sides(&self) -> u32 {
        self.regions
            .values()
            .map(|region| {
                let (area, sides) = region.area_and_sides(&self.fences, &self.garden);
                area * sides
            })
            .sum::<u32>()
    }
}

/// represent the side of a plot
#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Side {
    /// the value of a side is represented as binary digits
    fn value(&self) -> u8 {
        match self {
            Side::Top => 1,
            Side::Right => 2,
            Side::Bottom => 4,
            Side::Left => 8,
        }
    }

    fn all() -> Vec<Side> {
        vec![Side::Top, Side::Right, Side::Bottom, Side::Left]
    }

    fn turn_clockwise(&self) -> Side {
        match self {
            Side::Top => Side::Right,
            Side::Right => Side::Bottom,
            Side::Bottom => Side::Left,
            Side::Left => Side::Top,
        }
    }

    fn turn_anti_clockwise(&self, loc: usize, garden: &Garden) -> (Side, usize) {
        let (row, col) = garden.coord(loc);
        match self {
            Side::Top => (Side::Left, garden.loc(row - 1, col + 1)),
            Side::Right => (Side::Top, garden.loc(row + 1, col + 1)),
            Side::Bottom => (Side::Right, garden.loc(row + 1, col - 1)),
            Side::Left => (Side::Bottom, garden.loc(row - 1, col - 1)),
        }
    }
}

/// represent the fences around a given plot
/// sides are added using bitwise opration (each bit corresponds to a side, see `Side`)
#[derive(Clone, Copy, PartialEq, Debug)]
struct Fence(u8);

impl Fence {
    fn add(&mut self, side: Side) -> &mut Self {
        self.0 |= side.value();
        self
    }

    fn has(&self, side: &Side) -> bool {
        (self.0 & side.value()) != 0
    }

    /// find the first side if any (used to initiate the walk around
    fn first(&self) -> Option<Side> {
        for side in Side::all() {
            if self.has(&side) {
                return Some(side);
            }
        }
        None
    }
}

impl Default for Fence {
    fn default() -> Self {
        Fence(0)
    }
}

impl Fence {
    /// count the fences around a plot, useful for part 1
    fn count(&self) -> u32 {
        let mut count: u8 = 0;
        let mut value = self.0;
        while value > 0 {
            count += value & 1;
            value >>= 1;
        }
        count as u32
    }
}

//=====================================================
//                        tests
//=====================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use rstest_reuse::*;
    use std::fs;

    #[rstest]
    fn test(data: String) {
        assert_eq!(solve(&data).unwrap(), 1930);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 1206);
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
    ) {
    }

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

    #[test]
    fn test_fence_count() {
        assert_eq!(Fence(0).add(Side::Bottom).add(Side::Right).count(), 2);
    }

    #[rstest]
    #[case::region_0_r(0, 10)]
    #[case::region_1_i(1, 4)]
    #[case::region_2_c(2, 22)]
    #[case::region_3_f(3, 12)]
    #[case::region_4_v(4, 10)]
    #[case::region_5_j(5, 12)]
    #[case::region_6_c(6, 4)]
    #[case::region_7_e(7, 8)]
    #[case::region_8_i(8, 16)]
    #[case::region_9_m(9, 6)]
    #[case::region_10_s(10, 6)]
    fn test_walk_around(
        #[case] id_region: u32,
        #[case] expected_sides: u32,
        garden_map: GardenMap,
    ) {
        let region = garden_map.regions.get(&id_region).unwrap();
        let count = region.walk_around(&garden_map.fences, &garden_map.garden);
        assert_eq!(count, expected_sides);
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
