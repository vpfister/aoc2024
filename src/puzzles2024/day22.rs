use anyhow::{anyhow, Result};

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    let result = data
        .lines()
        .map(|line| {
            line.parse::<u64>()
                .or_else(|err| Err(anyhow!("invalid seed: {line} ({err})")))
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .map(|seed| gen(seed).skip(1999).next().unwrap())
        .sum::<u64>();
    Ok(format!("{result}"))
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    Ok("".to_string())
}

//=====================================================

struct SecretIter(u64);

fn gen(seed: u64) -> SecretIter {
    SecretIter(seed)
}

impl Iterator for SecretIter {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        self.0 ^= self.0 << 6;
        self.0 %= 16777216;
        self.0 ^= self.0 >> 5;
        self.0 %= 16777216;
        self.0 ^= self.0 * 2048;
        self.0 %= 16777216;
        Some(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "37327623");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "");
    }

    //============================================================= iternal

    #[test]
    fn test_generate_10() {
        let actual = gen(123).take(10).collect::<Vec<_>>();
        assert_eq!(
            actual,
            vec![
                15887950, 16495136, 527345, 704524, 1553684, 12683156, 11100544, 12249484, 7753432,
                5908254
            ]
        )
    }

    #[rstest]
    #[case(1, 8685429)]
    #[case(10, 4700978)]
    #[case(100, 15273692)]
    #[case(2024, 8667524)]
    fn test_generate_2000(#[case] seed: u64, #[case] expected: u64) {
        assert_eq!(gen(seed).skip(1999).next().unwrap(), expected);
    }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_22_test_input.txt").unwrap()
    }
}
