use std::collections::BTreeMap;

// decompose un unsigned integer in a product of primes
pub fn factors(n: u32) -> BTreeMap<u32, u32> {
    let mut factors: BTreeMap<u32, u32> = BTreeMap::new();
    let mut nn = n;
    let mut i = 2;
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

/// find the divisors of an unsigned int
pub fn divisors(n: u32) -> Vec<u32> {
    let factors = factors(n);
    let primes = factors.keys().cloned().collect::<Vec<_>>();

    fn generate(
        k: usize,
        res: Vec<u32>,
        primes: &Vec<u32>,
        factors: &BTreeMap<u32, u32>,
    ) -> Vec<u32> {
        if k == primes.len() {
            vec![1]
        } else {
            let mut result = Vec::new();
            let rest = generate(k + 1, res, primes, factors);
            let prime = primes[k];
            for factor in rest {
                let mut prime_exp = 1;
                for _ in 0..factors[&prime] + 1 {
                    result.push(factor * prime_exp);
                    prime_exp *= prime;
                }
            }
            result
        }
    }

    generate(0, Vec::new(), &primes, &factors)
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

    #[test]
    fn test_divisors() {
        let actual = divisors(48);
        assert_eq!(actual, vec![1, 2, 4, 8, 16, 3, 6, 12, 24, 48]);
    }
}
