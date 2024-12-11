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
    fn test(data: String) {
        assert_eq!(solve(data.as_str()).unwrap(), 0);  // 55312
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 0);
    }

    //=============================================================

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_11_test_input.txt").unwrap()
    }

}
