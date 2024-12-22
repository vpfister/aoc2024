use anyhow::{anyhow, Result};
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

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
    let seeds: Vec<u64> = data
        .lines()
        .map(|line| {
            line.parse::<u64>()
                .or_else(|err| Err(anyhow!("invalid seed: {line} ({err})")))
        })
        .collect::<Result<Vec<_>>>()?;
    let (_, value) = observe_sequences(&seeds).get_best();
    Ok(format!("{value}").to_string())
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

fn price<T>(src: T) -> Box<dyn Iterator<Item = u32>>
where
    T: Iterator<Item = u64> + 'static,
    <T as Iterator>::Item: Clone,
{
    let iter = src.map(|value| (value % 10) as u32);
    Box::new(iter)
}

fn price_diff<T>(price: T) -> Box<dyn Iterator<Item = (u32, i32)>>
where
    T: Iterator<Item = u32> + 'static,
    <T as Iterator>::Item: Clone,
{
    let diff = price
        .tuple_windows()
        .map(|(previous, current)| (current, current as i32 - previous as i32));
    Box::new(diff)
}

fn diff_to_seq(d0: i32, d1: i32, d2: i32, d3: i32) -> u32 {
    let d0 = u32::try_from(10 + d0).unwrap();
    let d1 = u32::try_from(10 + d1).unwrap();
    let d2 = u32::try_from(10 + d2).unwrap();
    let d3 = u32::try_from(10 + d3).unwrap();
    d0 + 20 * (d1 + 20 * (d2 + 20 * d3))
}

fn price_diff_seq<T>(price_diff: T) -> Box<dyn Iterator<Item = (u32, u32)>>
where
    T: Iterator<Item = (u32, i32)> + 'static,
    <T as Iterator>::Item: Clone,
{
    let diff = price_diff
        .tuple_windows()
        .map(|((_, d0), (_, d1), (_, d2), (p, d3))| (p, diff_to_seq(d0, d1, d2, d3)));
    Box::new(diff)
}

#[derive(Debug)]
struct SequenceData {
    value: u32,
    visited: BTreeSet<usize>,
}

struct SequenceObserver {
    data: BTreeMap<u32, SequenceData>,
}

impl SequenceObserver {
    fn new() -> SequenceObserver {
        SequenceObserver {
            data: Default::default(),
        }
    }

    fn observe(&mut self, index: usize, seq: u32, price: u32) {
        self.data
            .entry(seq)
            .and_modify(|seq_data| {
                if !seq_data.visited.contains(&index) {
                    seq_data.value += price;
                    seq_data.visited.insert(index);
                }
            })
            .or_insert_with(|| SequenceData {
                value: price,
                visited: BTreeSet::from([index]),
            });
    }

    fn get_best(&self) -> (u32, u32) {
        self.data
            .iter()
            .max_by(|(_, a), (_, b)| a.value.cmp(&b.value))
            .map(|(seq, data)| (*seq, data.value))
            .unwrap()
    }
}

fn observe_sequences(seeds: &Vec<u64>) -> SequenceObserver {
    let mut iters = seeds
        .iter()
        .cloned()
        .map(|seed| {
            let src = price(once(seed).chain(gen(seed).take(2000)));
            let price_diff_iter = price_diff(src);
            price_diff_seq(price_diff_iter)
        })
        .collect::<Vec<_>>();
    let mut observer = SequenceObserver::new();

    let mut go_on = true;
    while go_on {
        for (index, iter) in &mut iters.iter_mut().enumerate() {
            if let Some((price, seq)) = iter.next() {
                observer.observe(index, seq, price);
            } else {
                go_on = false;
            }
        }
    }
    observer
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;
    use std::iter::once;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "37327623");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "24");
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

    #[test]
    fn test_price() {
        let src = once(123).chain(gen(123));
        let actual = price(src.take(10)).collect::<Vec<_>>();
        assert_eq!(actual, vec![3, 0, 6, 5, 4, 4, 6, 4, 4, 2])
    }

    #[test]
    fn test_price_diff() {
        let src = price(once(123).chain(gen(123)));
        let actual = price_diff(src).take(9).collect::<Vec<_>>();
        assert_eq!(
            actual,
            vec![
                (0, -3),
                (6, 6),
                (5, -1),
                (4, -1),
                (4, 0),
                (6, 2),
                (4, -2),
                (4, 0),
                (2, -2),
            ]
        )
    }

    #[test]
    fn test_price_diff_seq() {
        let src = price(once(123).chain(gen(123)));
        let price_diff_iter = price_diff(src).take(9);
        let actual = price_diff_seq(price_diff_iter).take(9).collect::<Vec<_>>();
        assert_eq!(
            actual,
            vec![
                (4, 10 - 3 + 20 * (10 + 6 + 20 * (10 - 1 + 20 * (10 - 1)))),
                (4, 83796),
                (6, 100189),
                (4, 69009),
                (4, 83450),
                (2, 68172),
            ]
        )
    }

    #[rstest]
    #[case(-3, 6, -1, -1, 75927)]
    #[case(6, -1, -1, 0, 83796)]
    #[case(-1, -1, 0, 2, 100189)]
    fn test_diff_to_seq(
        #[case] d0: i32,
        #[case] d1: i32,
        #[case] d2: i32,
        #[case] d3: i32,
        #[case] expected: u32,
    ) {
        assert_eq!(diff_to_seq(d0, d1, d2, d3), expected);
    }

    #[test]
    fn test_observe_sequences() {
        let seeds: Vec<u64> = vec![1, 2, 3, 2024];
        let obs = observe_sequences(&seeds);
        let seq = diff_to_seq(-2, 1, -1, 3);
        let data = obs.data.get(&seq).unwrap();
        assert_eq!(data.value, 23);
    }

    #[test]
    fn test_best_sequence() {
        let seeds: Vec<u64> = vec![1, 2, 3, 2024];
        let (seq, value) = observe_sequences(&seeds).get_best();
        let expected = diff_to_seq(-2, 1, -1, 3);
        assert_eq!(value, 23);
        assert_eq!(seq, expected);
    }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_22_test_input.txt").unwrap()
    }
}
