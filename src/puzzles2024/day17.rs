use anyhow::Result;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    Ok(0_i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(0_i64)
}

//=====================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), 0);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 0);
    }

    //============================================================= iternal

    #[rstest]
    #[case::first()]
    fn test_me() {
        assert_eq!(1 + 1, 2);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_17_test_input.txt").unwrap()
    }
}
