use anyhow::Result;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    Ok("".to_string())
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    Ok("".to_string())
}

//=====================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "");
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
        fs::read_to_string("data/year_2024/day_18_test_input.txt").unwrap()
    }
}
