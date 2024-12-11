use anyhow::Result;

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
    Ok(0_i64)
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
    stones.into_iter().flat_map(|stone| evolve_stone(stone).into_iter()).collect()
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
        assert_eq!(solve2(data.as_str()).unwrap(), 0);
    }


    //============================================================= iternal

    #[test]
    fn test_evolve_0_to_one() {
        assert_eq!(evolve_stone(0), vec![1]);
    }

    #[test]
    fn test_evolve_even_digits() {
        assert_eq!(evolve_stone(23), vec![2, 3]);
    }

    #[test]
    fn test_evolve_even_digits_with_zero() {
        assert_eq!(evolve_stone(1000), vec![10, 0]);
    }

    #[test]
    fn test_evolve_odd_digits() {
        assert_eq!(evolve_stone(2), vec![4048]);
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

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_11_test_input.txt").unwrap()
    }
}
