use anyhow::{anyhow, Result};
use itertools::Itertools;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

pub fn solve(data: &str) -> Result<i32> {
    let (rules, updates) = read_data(data)?;
    let rules = RuleIndex::new(rules)?;
    let result: u32 = updates
        .iter()
        .filter_map(|update| match is_update_sorted(update, &rules) {
            true => {
                let value = get_middle_value(update);
                Some(value)
            }
            false => None,
        })
        .sum::<Result<_>>()?;
    Ok(result as i32)
}

pub fn solve2(data: &str) -> Result<i32> {
    let (rules, updates) = read_data(data)?;
    let rules = RuleIndex::new(rules)?;
    let result: u32 = updates
        .iter()
        .filter_map(|update| match is_update_sorted(update, &rules) {
            false => {
                let update = reorder_update(update, &rules);
                let value = get_middle_value(&update);
                Some(value)
            }
            true => None,
        })
        .sum::<Result<_>>()?;
    Ok(result as i32)
}

/// indexed representation of the rules
///
/// `lefts` is a map `left` -> set of `right` built from the `left|right` rules
/// `rights` is a set of the `right` values
struct RuleIndex {
    lefts: HashMap<u32, Rc<RefCell<HashSet<u32>>>>,
    rights: HashSet<u32>,
}

impl RuleIndex {
    fn new(rules: Vec<(u32, u32)>) -> Result<RuleIndex> {
        let mut lefts: HashMap<u32, Rc<RefCell<HashSet<u32>>>> = HashMap::new();
        let mut rights: HashSet<u32> = HashSet::new();
        for (left, right) in rules {
            match lefts.get(&left) {
                Some(values) => {
                    values.borrow_mut().deref_mut().insert(right);
                }
                None => {
                    lefts.insert(left, Rc::new(RefCell::new(HashSet::from([right]))));
                }
            }
            rights.insert(right);
        }
        Ok(RuleIndex { lefts, rights })
    }

    /// get all the values that must come after `key` according to the rules
    /// as an optional set (None if empty)
    fn must_be_after(&self, key: u32) -> Option<HashSet<u32>> {
        Some(self.lefts.get(&key)?.borrow().deref().clone())
    }

    /// test if a value appears on the right side of any rule
    fn should_be_after_some(&self, key: &u32) -> bool {
        self.rights.contains(key)
    }
}

fn read_data(data: &str) -> Result<(Vec<(u32, u32)>, Vec<Vec<u32>>)> {
    let mut lines = data.lines().map(|line| line.trim());

    let rules = lines
        .take_while_ref(|line| !line.is_empty())
        .filter(|line| !line.is_empty())
        .map(|line| read_rule(line))
        .collect::<Result<Vec<_>>>()?;

    let updates = lines
        .filter(|line| !line.is_empty())
        .map(|line| read_update(line))
        .collect::<Result<Vec<_>>>()?;

    Ok((rules, updates))
}

fn read_rule(s: &str) -> Result<(u32, u32)> {
    if let Some((left, right)) = s.split_once('|') {
        let left = left.parse::<u32>()?;
        let right = right.parse::<u32>()?;
        Ok((left, right))
    } else {
        Err(anyhow!("bad rule format: {s}"))
    }
}

fn read_update(s: &str) -> Result<Vec<u32>> {
    s.split(',')
        .map(|item| {
            item.parse::<u32>()
                .or_else(|err| Err(anyhow!("error parsing '{s}' ({err})")))
        })
        .collect::<Result<Vec<_>>>()
}

/// check if a series of updates is sorted according the rules
fn is_update_sorted(updates: &Vec<u32>, rules: &RuleIndex) -> bool {
    let mut pages_before = Vec::<u32>::new();
    for page in updates {
        match rules.must_be_after(*page) {
            None => {
                if rules.should_be_after_some(page) {
                    pages_before.push(*page);
                }
            }
            Some(must_be_after) => {
                if pages_before
                    .iter()
                    .any(|page_before| must_be_after.contains(page_before))
                {
                    return false;
                }
                pages_before.push(*page);
            }
        }
    }
    true
}

fn get_middle_value(update: &Vec<u32>) -> Result<u32> {
    let n = update.len();
    match n % 2 {
        0 => Err(anyhow!("update contains even number of pages: {n}")),
        1 => Ok(update[(n - 1) / 2]),
        _ => unreachable!(),
    }
}

fn reorder_update(update: &Vec<u32>, rules: &RuleIndex) -> Vec<u32> {
    let mut result = Vec::<u32>::from(&update[..1]);
    for page in &update[1..] {
        match rules.must_be_after(*page) {
            None => result.push(*page),
            Some(must_be_after) => {
                let insert_at_index = result.iter().position(|p| must_be_after.contains(p));
                match insert_at_index {
                    None => result.push(*page),
                    Some(insert_at_index) => result.insert(insert_at_index, *page),
                };
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_05_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 143);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 123);
    }

    #[test]
    fn test_read_data() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let (rules, updates) = read_data(data.as_str()).unwrap();
        assert_eq!(rules.len(), 21);
        assert_eq!(updates.len(), 6);
    }

    #[test]
    fn test_sorter_new() {
        let sorter = RuleIndex::new(vec![(1, 2), (3, 4), (3, 5)]).unwrap();

        assert_eq!(sorter.must_be_after(1).unwrap().len(), 1);
        assert!(sorter.must_be_after(1).unwrap().contains(&2));

        assert!(sorter.must_be_after(2).is_none());

        assert_eq!(sorter.must_be_after(3).unwrap().len(), 2);
        assert!(sorter.must_be_after(3).unwrap().contains(&4));
        assert!(sorter.must_be_after(3).unwrap().contains(&5));
    }

    #[rstest]
    #[case::update_1(0, true)]
    #[case::update_2(1, true)]
    #[case::update_3(2, true)]
    #[case::update_4(3, false)]
    #[case::update_5(4, false)]
    #[case::update_6(5, false)]
    fn test_rule_is_sorted(#[case] update_index: usize, #[case] expected: bool) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let (rules, updates) = read_data(data.as_str()).unwrap();
        let sorter = RuleIndex::new(rules).unwrap();

        let actual = is_update_sorted(&updates[update_index], &sorter);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_middle_value() {
        assert_eq!(get_middle_value(&vec![75, 47, 61, 53, 29]).unwrap(), 61);
    }

    #[rstest]
    #[case::update_4(3, vec![97,75,47,61,53])]
    #[case::update_5(4, vec![61,29,13])]
    #[case::update_6(5, vec![97,75,47,29,13])]
    fn test_reorder_update(#[case] update_index: usize, #[case] expected: Vec<u32>) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let (rules, updates) = read_data(data.as_str()).unwrap();
        let sorter = RuleIndex::new(rules).unwrap();

        let actual = reorder_update(&updates[update_index], &sorter);
        assert_eq!(actual, expected);
    }
}
