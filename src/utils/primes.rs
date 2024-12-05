use std::collections::{BTreeMap, HashMap};

// decompose un unsigned integer in a product of primes
pub fn factors(n: u32) -> BTreeMap<u32, u32> {
    let mut factors: BTreeMap<u32, u32> = BTreeMap::new();
    let mut nn = n;
    let mut i= 2;
    let i_max = num::integer::sqrt(nn);
    while i <= i_max {
        while nn % i == 0 {
            let new_count = match factors.get(&i) {
                Some(count) => count + 1,
                None => 1,
            };
            factors.insert(i, new_count);
            nn = num::integer::div_floor(nn, i);
        }
        i += 1;
    }
    if nn > 1 {
        let new_count = match factors.get(&nn) {
            Some(count) => count + 1,
            None => 1,
        };
        factors.insert(nn, new_count);
    }
    factors
}

pub fn divisors(n: u32) {
    let factors = factors(n);


}

struct Divisors {
    factors: BTreeMap<u32, u32>,
    primes: Vec<u32>,
    k: u32,
}

impl Divisors {
    fn new(factors: &BTreeMap<u32, u32>) -> Self {
        Divisors {
            factors: BTreeMap::from(factors),
            primes: factors.keys().cloned().collect::<Vec<_>>(),
            k: 0,
        }
    }
}

impl Iterator for Divisors {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factors() {
        let actual = factors(48);
        assert_eq!(actual.len(), 2);
        assert_eq!(actual.get(&2), Some(&4));
        assert_eq!(actual.get(&3), Some(&1));
    }
}