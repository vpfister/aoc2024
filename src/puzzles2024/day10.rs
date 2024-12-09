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
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_10_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }
}
