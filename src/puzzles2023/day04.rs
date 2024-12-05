use std::cell::RefCell;
use anyhow::{anyhow, Error, Result};
use itertools::Itertools;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::fmt::Debug;
use std::rc::Rc;
use std::str::FromStr;
use num::BigInt;

static EPS: f64 = 1e-7;
static LOWER: f64 = 2e14;
static UPPER: f64 = 4e14;

pub fn solve(data: &str) -> Result<i32> {
    solve_with_bounds(data, LOWER, UPPER)
}

pub fn solve_with_bounds(data: &str, lower: f64, upper: f64) -> Result<i32> {
    let result = data
        .lines()
        .filter_map(|line| Trajectory::<f64>::from_str(line).ok())
        .combinations_with_replacement(2)
        .filter_map(|v| {
            if v[0] != v[1] {
                if v[0].intersects_with(&v[1], lower, upper) {
                    return Some(());
                }
            }
            None
        })
        .count();
    Ok(result as i32)
}

struct PairKey(usize, usize);
struct PairData<T> {
    i0: usize,
    i1: usize,
    t0: u32,
    t1: u32,
    trajectory: Trajectory<T>
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    let result = data
        .lines()
        .map(|line| Trajectory::<BigInt>::from_str(line))
        .collect::<Result<Vec<_>>>()?;
    let mut pairs : HashMap<(usize, usize), Rc<RefCell<HashMap<>>>> HashMap::new();
    Ok(0)
}

#[derive(Debug, PartialEq, Clone)]
struct Location<T> {
    x: T,
    y: T,
    z: T,
}

impl<T> FromStr for Location<T>
where
    T: num::Num + FromStr + Clone,
    <T as FromStr>::Err: Debug,
{
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let values = parse_values_xyz::<T>(s)?;
        Ok(Location {
            x: values[0].clone(),
            y: values[1].clone(),
            z: values[2].clone(),
        })
    }
}

fn parse_values_xyz<T>(s: &str) -> Result<Vec<T>>
where
    T: FromStr + Clone,
    <T as FromStr>::Err: Debug,
{
    let values = s
        .split(',')
        .map(|v| {
            v.trim()
                .parse::<T>()
                .or_else(|err| Err(anyhow!("Error parsing '{s}' ({:?})", err)))
        })
        .collect::<Result<Vec<T>>>()?;
    if values.len() != 3 {
        return Err(anyhow!("incorrect value count: {:?}", values.len()));
    }
    Ok(values)
}

#[derive(Debug, PartialEq, Clone)]
struct Velocity<T> {
    x: T,
    y: T,
    z: T,
}

impl<T> FromStr for Velocity<T>
where
    T: FromStr + Clone,
    <T as FromStr>::Err: Debug,
{
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let values = parse_values_xyz::<T>(s)?;
        Ok(Velocity {
            x: values[0].clone(),
            y: values[1].clone(),
            z: values[2].clone(),
        })
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Trajectory<T> {
    location: Location<T>,
    velocity: Velocity<T>,
}

impl Trajectory<f64> {
    fn intersects_with(&self, other: &Trajectory<f64>, lower: f64, upper: f64) -> bool {
        Self::intersect(self, other, lower, upper)
    }

    fn intersect(p0: &Trajectory<f64>, p1: &Trajectory<f64>, lower: f64, upper: f64) -> bool {
        if let Some(location) = p0.calc_intersection_with(p1, 0.5 * (lower + upper)) {
            if location.x < lower || location.y < lower || location.x > upper || location.y > upper
            {
                return false; // outside region
            }

            if ((location.x - p0.location.x) * p0.velocity.x < -EPS)
                || ((location.y - p0.location.y) * p0.velocity.y < -EPS)
                || ((location.x - p1.location.x) * p1.velocity.x < -EPS)
                || ((location.y - p1.location.y) * p1.velocity.y < -EPS)
            {
                return false; // intersects in the past
            }
        } else {
            return false; // no intersection
        }

        true
    }

    fn calc_intersection_with(
        &self,
        other: &Trajectory<f64>,
        default: f64,
    ) -> Option<Location<f64>> {
        let d = other.velocity.x * self.velocity.y - self.velocity.x * other.velocity.y;
        let mut x = other.velocity.x * self.velocity.y * self.location.x
            - self.velocity.x * other.velocity.y * other.location.x
            - other.velocity.x * self.velocity.x * self.location.y
            + self.velocity.x * other.velocity.x * other.location.y;
        let mut y = other.velocity.y * self.velocity.y * self.location.x
            - self.velocity.y * other.velocity.y * other.location.x
            - other.velocity.y * self.velocity.x * self.location.y
            + self.velocity.y * other.velocity.x * other.location.y;
        if d.abs() < EPS {
            if x.abs() > EPS || y.abs() > EPS {
                return None;
            } else {
                x = default;
                y = default;
            }
        } else {
            x /= d;
            y /= d;
        }
        Some(Location { x, y, z: 0. })
    }
}

impl<T> FromStr for Trajectory<T>
where
    T: FromStr + Clone + num::Num,
    <T as FromStr>::Err: Debug,
{
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (location, velocity) = s.split_once("@").ok_or(anyhow!("Bad format: {s}"))?;
        Ok(Trajectory {
            location: Location::from_str(location)?,
            velocity: Velocity::from_str(velocity)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use float_cmp::approx_eq;
    use rstest::rstest;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2023/day_04_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve_with_bounds(data.as_str(), 7., 27.).unwrap();
        assert_eq!(actual, 2);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[test]
    fn test_calc_intersect() {
        let p0 = Trajectory::<f64>::from_str("19, 13, 30 @ -2, 1, -2").unwrap();
        let p1 = Trajectory::<f64>::from_str("18, 19, 22 @ -1, -1, -2").unwrap();
        let loc = p0.calc_intersection_with(&p1, 10.).unwrap();
        assert!(approx_eq!(f64, loc.x, 14.333, epsilon = 1e-3));
        assert!(approx_eq!(f64, loc.y, 15.333, epsilon = 1e-3));
    }

    #[test]
    fn test_calc_no_intersect() {
        let p0 = Trajectory::<f64>::from_str("18, 19, 22 @ -1, -1, -2").unwrap();
        let p1 = Trajectory::<f64>::from_str("20, 25, 34 @ -2, -2, -4").unwrap();
        let actual = p0.calc_intersection_with(&p1, 10.);
        assert!(actual.is_none());
    }

    #[rstest]
    #[case::intersects(
        Trajectory::<f64>::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Trajectory::<f64>::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        true,
    )]
    #[case::intersects(
        Trajectory::<f64>::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Trajectory::<f64>::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        true,
    )]
    #[case::outside(
        Trajectory::<f64>::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Trajectory::<f64>::from_str("12, 31, 28 @ -1, -2, -1").unwrap(),
        false,
    )]
    #[case::p0_in_the_past(
        Trajectory::<f64>::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Trajectory::<f64>::from_str("20, 19, 15 @ 1, -5, -3").unwrap(),
        false,
    )]
    #[case::parallel(
        Trajectory::<f64>::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        Trajectory::<f64>::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        false,
    )]
    #[case::outside(
        Trajectory::<f64>::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        Trajectory::<f64>::from_str("12, 31, 28 @ -1, -2, -1").unwrap(),
        false,
    )]
    #[case::both_in_the_past(
        Trajectory::<f64>::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        Trajectory::<f64>::from_str("20, 19, 15 @ 1, -5, -3").unwrap(),
        false,
    )]
    #[case::outside(
        Trajectory::<f64>::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        Trajectory::<f64>::from_str("12, 31, 28 @ -1, -2, -1").unwrap(),
        false,
    )]
    #[case::p1_in_the_past(
        Trajectory::<f64>::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        Trajectory::<f64>::from_str("20, 19, 15 @ 1, -5, -3").unwrap(),
        false,
    )]
    fn test_intersect(
        #[case] p0: Trajectory<f64>,
        #[case] p1: Trajectory<f64>,
        #[case] expected: bool,
    ) {
        let actual = p0.intersects_with(&p1, 7., 27.);
        assert_eq!(actual, expected);
    }
}
