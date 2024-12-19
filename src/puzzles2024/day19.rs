use anyhow::{anyhow, Result};
use std::collections::HashMap;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    let count = Onsen::from_str(data)?.count_possible_patterns();
    Ok(format!("{count}").to_string())
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    Ok("".to_string())
}

//=====================================================

struct Onsen {
    towels: Vec<String>,
    towels_index: HashMap<String, usize>,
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
        let mut towels_index = HashMap::<String, usize>::new();
        for (i, s) in towels.iter().cloned().enumerate() {
            towels_index.insert(s, i);
        }
        let onsen = Onsen {
            towels,
            patterns,
            towels_index,
        };
        Ok(onsen)
    }

    fn find_patterns(&self, target: &str) -> Option<Vec<usize>> {
        let mut cache = HashMap::<String, Option<Vec<usize>>>::new();
        self.find_patterns_with_cache(target, &mut cache)
    }

    fn find_patterns_with_cache(&self, target: &str, cache: &mut HashMap<String, Option<Vec<usize>>>) -> Option<Vec<usize>> {
        if let Some(result) = cache.get(target) {
            // println!("cache hit for: {target}");
            return result.clone();
        }
        // println!("\n=============== target={target}");
        let n = target.len();
        let mut result = Option::<Vec<usize>>::None;
        for i in (1..=n).rev() {
            let head = &target[0..i];
            // println!("[{i}] head={head}");
            if let Some(head_id) = self.towels_index.get(head) {
                if i < n {
                    let tail = &target[i..n];
                    // println!("      tail={tail}");
                    if let Some(tail) = self.find_patterns_with_cache(tail, cache) {
                        // println!("          tail -> {tail:?}");
                        let res = std::iter::once(*head_id)
                            .chain(tail.into_iter())
                            .collect::<Vec<_>>();
                        // println!("      OK: result -> {res:?}");
                        result = Some(res);
                        break;
                    }
                } else {
                    let res = vec![*head_id];
                    // println!("      OK: {res:?}");
                    result = Some(res);
                    break;
                }
            }
        }
        cache.insert(target.to_string(), result.clone());
        result
    }

    fn count_possible_patterns(&self) -> usize {
        self.patterns
            .iter()
            .filter_map(|pattern| self.find_patterns(pattern))
            .count()
    }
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
        assert_eq!(solve2(data.as_str()).unwrap(), "");
    }

    //============================================================= iternal

    #[rstest]
    fn test_parse_onsen_towels(onsen: Onsen) {
        assert!(onsen.towels_index.contains_key("wr"));
        assert_eq!(onsen.towels[1], "wr");
    }

    #[rstest]
    fn test_parse_onsen_patterns(onsen: Onsen) {
        assert_eq!(onsen.patterns[1], "bggr");
    }

    #[rstest]
    #[case::ex_1("brwrr", Some(vec![7, 1, 0]))]
    #[case::ex_2("bggr", Some(vec![2, 3, 3, 0]))]
    #[case::ex_3("gbbr", Some(vec![6, 7]))]
    #[case::ex_4_other("rrbgbr", Some(vec![0, 5, 6, 0]))]
    #[case::ex_5("ubwu", None)]
    #[case::ex_6("bwurrg", Some(vec![4, 0, 0, 3]))]
    #[case::ex_6("brgr", Some(vec![7, 3, 0]))]
    #[case::ex_5("bbrgwb", None)]
    fn test_find_pattern(#[case] target: &str, #[case] expected: Option<Vec<usize>>, onsen: Onsen) {
        assert_eq!(onsen.find_patterns(target), expected);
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
