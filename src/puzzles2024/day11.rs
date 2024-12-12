use anyhow::Result;
use std::collections::BTreeMap;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let mut stones = parse_data(data);
    for _ in 0..25 {
        stones = evolve_stones(stones);
    }
    Ok(stones.len() as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    let stones = parse_data(data);
    let mut evolution = Evolution::new();
    let res = evolution.count_stones(stones, 75);
    Ok(res as i64)
}

fn parse_data(s: &str) -> Vec<u64> {
    s.split_whitespace()
        .filter_map(|num| num.trim().parse::<u64>().ok())
        .collect::<Vec<_>>()
}

fn evolve_stone(stone: u64) -> Vec<u64> {
    if stone == 0 {
        vec![1]
    } else {
        let s = stone.to_string();
        let n = s.len();
        if n % 2 == 0 {
            let (left, right) = s.split_at(n / 2);
            vec![left.parse().unwrap(), right.parse().unwrap()]
        } else {
            vec![stone * 2024]
        }
    }
}

fn evolve_stones(stones: Vec<u64>) -> Vec<u64> {
    stones
        .into_iter()
        .flat_map(|stone| evolve_stone(stone).into_iter())
        .collect()
}

struct Evolution {
    cache: BTreeMap<(u64, u32), u64>,
    call_counter: u32,
}

impl Evolution {
    fn new() -> Evolution {
        Evolution {
            cache: BTreeMap::new(),
            call_counter: 0,
        }
    }

    fn count_stone(&mut self, stone: u64, blinks: u32) -> u64 {
        if let Some(cached) = self.cache.get(&(stone, blinks)) {
            // println!("Evolution::count_stones({stone}, {blinks}): hit cache -> {}", cached);
            return *cached;
        }
        self.call_counter += 1;
        // println!("Evolution::count_stones({stone}, {blinks}): call_counter -> {}", self.call_counter);
        let count = if blinks > 0 {
            evolve_stone(stone)
                .into_iter()
                .map(|s| self.count_stone(s, blinks - 1))
                .sum()
        } else {
            1
        };
        self.cache.insert((stone, blinks), count);
        count
    }

    fn count_stones(&mut self, stones: Vec<u64>, blinks: u32) -> u64 {
        stones
            .into_iter()
            .map(|stone| self.count_stone(stone, blinks))
            .sum()
    }
}

//=====================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[test]
    fn test() {
        assert_eq!(solve("125 17").unwrap(), 55312);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 226596360258785);
    }

    //============================================================= iternal

    #[rstest]
    #[case::zero_to_one(0, vec![1])]
    #[case::even_digits(23, vec![2, 3])]
    #[case::even_digits_with_zero(1000, vec![10, 0])]
    #[case::odd_digits(2, vec![4048])]
    fn test_evolve_stone(#[case] stone: u64, #[case] expected: Vec<u64>) {
        assert_eq!(evolve_stone(stone), expected);
    }

    #[rstest]
    #[case(vec![0, 1, 10, 99, 999], vec![1, 2024, 1, 0, 9, 9, 2021976])]
    #[case(vec![125, 17], vec![253000, 1, 7])]
    #[case(vec![253000, 1, 7], vec![253, 0, 2024, 14168])]
    #[case(vec![253, 0, 2024, 14168], vec![512072, 1, 20, 24, 28676032])]
    #[case(vec![512072, 1, 20, 24, 28676032], vec![512, 72, 2024, 2, 0, 2, 4, 2867, 6032])]
    #[case(vec![512, 72, 2024, 2, 0, 2, 4, 2867, 6032], vec![1036288, 7, 2, 20, 24, 4048, 1, 4048, 8096, 28, 67, 60, 32])]
    #[case(vec![1036288, 7, 2, 20, 24, 4048, 1, 4048, 8096, 28, 67, 60, 32], vec![2097446912, 14168, 4048, 2, 0, 2, 4, 40, 48, 2024, 40, 48, 80, 96, 2, 8, 6, 7, 6, 0, 3, 2])]
    fn test_evolve_stones(#[case] stones: Vec<u64>, #[case] expected: Vec<u64>) {
        assert_eq!(evolve_stones(stones), expected);
    }

    #[rstest]
    #[case::from_0_depth_1(0, 1, 1, 2)]
    #[case::from_0_depth_4(0, 4, 4, 8)]
    #[case::from_0_depth_6(0, 6, 7, 16)]
    #[case::from_0_depth_7(0, 7, 14, 23)]
    #[case::from_0_depth_8(0, 8, 16, 31)]
    #[case::from_0_depth_9(0, 9, 20, 40)]
    fn test_evolution_count(
        #[case] stone: u64,
        #[case] blinks: u32,
        #[case] expected: u64,
        #[case] expected_calls: u32,
    ) {
        let mut evolution = Evolution::new();
        assert_eq!(evolution.count_stone(stone, blinks), expected);
        assert_eq!(evolution.call_counter, expected_calls);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_11_test_input.txt").unwrap()
    }
}
