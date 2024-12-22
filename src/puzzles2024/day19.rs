use anyhow::{anyhow, Result};
use memoize::memoize;

pub fn solve(data: &str) -> Result<String> {
    let count = Onsen::from_str(data)?.count_possible_patterns();
    Ok(format!("{count}").to_string())
}

pub fn solve2(data: &str) -> Result<String> {
    let count = Onsen::from_str(data)?.count_all_arrangements();
    Ok(format!("{count}").to_string())
}

//=====================================================

struct Onsen {
    towels: Vec<String>,
    patterns: Vec<String>,
}

impl Onsen {
    fn from_str(s: &str) -> Result<Onsen> {
        let (towels, patterns) = s.split_once("\n\n").ok_or(anyhow!("no blank line"))?;
        let towels = towels
            .split(",")
            .map(|s| s.trim().to_string())
            .collect::<Vec<_>>();
        let patterns = patterns
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();
        let onsen = Onsen { patterns, towels };
        Ok(onsen)
    }

    fn count_possible_patterns(&self) -> usize {
        let towels = self.towels.iter().map(|s| s.as_str()).collect::<Vec<_>>();
        self.patterns
            .iter()
            .map(|s| count_string_splits(s.to_string(), &towels))
            .filter(|count| *count > 0)
            .count()
    }

    fn count_all_arrangements(&self) -> usize {
        let towels = self.towels.iter().map(|s| s.as_str()).collect::<Vec<_>>();
        self.patterns
            .iter()
            .map(|s| count_string_splits(s.to_string(), &towels))
            .sum::<usize>()
    }
}

#[memoize(Ignore: patterns)]
fn count_string_splits(s: String, patterns: &Vec<&str>) -> usize {
    let mut count: usize = 0;
    for p in patterns {
        if s.starts_with(p) {
            if s.len() > p.len() {
                let tail = &s[p.len()..];
                count += count_string_splits(tail.to_string(), patterns);
            } else {
                count += 1
            }
        } else {
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "6");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "16");
    }

    //============================================================= iternal

    #[rstest]
    fn test_parse_onsen_towels(onsen: Onsen) {
        assert!(onsen.towels.contains(&"wr".to_string()));
    }

    #[rstest]
    fn test_parse_onsen_patterns(onsen: Onsen) {
        assert_eq!(onsen.patterns[1], "bggr");
    }

    #[rstest]
    #[case::single_b("b", 1)]
    #[case::single_r("r", 1)]
    #[case::bad_color("x", 0)]
    #[case::br_2("br", 2)]
    #[case::ex_1("brwrr", 2)]
    #[case::ex_2("bggr", 1)]
    #[case::ex_3("gbbr", 4)]
    #[case::ex_4("rrbgbr", 6)]
    #[case::ex_5("bwurrg", 1)]
    #[case::ex_6("bwurrg", 1)]
    #[case::ex_7_none("ubwu", 0)]
    #[case::ex_8_none("bbrgwb", 0)]
    fn test_count_string_splits(#[case] s: String, #[case] expected: usize, onsen: Onsen) {
        let towels = onsen.towels.iter().map(|s| s.as_str()).collect::<Vec<_>>();
        assert_eq!(count_string_splits(s, &towels), expected);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_19_test_input.txt").unwrap()
    }

    #[fixture]
    fn onsen(data: String) -> Onsen {
        Onsen::from_str(&data).unwrap()
    }
}
