use anyhow::{anyhow, Result};
use itertools::Itertools;
use std::cmp::PartialEq;

static EPS: f64 = 1e-7;
static LOWER: f64 = 2e14;
static UPPER: f64 = 4e14;

pub fn solve(data: &str) -> Result<i32> {
    solve_with_bounds(data, LOWER, UPPER)
}

pub fn solve_with_bounds(data: &str, lower: f64, upper: f64) -> Result<i32> {
    let result = data
        .lines()
        .filter_map(|line| Path::from_str(line).ok())
        .combinations_with_replacement(2)
        .filter(|v| v[0] != v[1])
        .map(|v| (v[0].clone(), v[1].clone()))
        .filter(|(p0, p1)| intersect(p0, p1, lower, upper))
        .count();
    Ok(result as i32)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i32> {
    Ok(0)
}

#[derive(Clone, Debug)]
struct Path {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
}

impl Path {
    fn from_str(s: &str) -> Result<Path> {
        let (position, velocity) = s.split_once("@").unwrap();
        let (x, y, z) = parse_point(position)?;
        let (vx, vy, vz) = parse_point(velocity)?;
        Ok(Path {
            x,
            y,
            z,
            vx,
            vy,
            vz,
        })
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x
            && self.y == other.y
            && self.z == other.z
            && self.vx == other.vx
            && self.vy == other.vy
            && self.vz == other.vz
    }
}

fn parse_point(s: &str) -> Result<(f64, f64, f64)> {
    // println!("parse_point: {}", s);
    let mut position = s.split(',').map(|v| v.trim().parse::<f64>().unwrap());
    let x = position.next().ok_or(anyhow!("Bad format"))?;
    let y = position.next().ok_or(anyhow!("Bad format"))?;
    let z = position.next().ok_or(anyhow!("Bad format"))?;
    Ok((x, y, z))
}

fn intersect(p0: &Path, p1: &Path, lower: f64, upper: f64) -> bool {
    if let Some((x, y)) = calc_intersection(
        p0.x,
        p0.y,
        p0.vx,
        p0.vy,
        p1.x,
        p1.y,
        p1.vx,
        p1.vy,
        0.5 * (lower + upper),
    ) {
        if x < lower || y < lower || x > upper || y > upper {
            // println!(
            //     "out of bounds: x = {}, y = {}, p0 = {:?}, p1 = {:?}",
            //     x, y, p0, p1
            // );
            return false;
        }

        if ((x - p0.x) * p0.vx < -EPS)
            || ((y - p0.y) * p0.vy < -EPS)
            || ((x - p1.x) * p1.vx < -EPS)
            || ((y - p1.y) * p1.vy < -EPS)
        {
            // println!("intersects in past: p0 = {:?}, p1 = {:?}", p0, p1);
            return false;
        }
    } else {
        // println!("no intersection: p0 = {:?}, p1 = {:?}", p0, p1);
        return false;
    }

    true
}

fn calc_intersection(
    x0: f64,
    y0: f64,
    vx0: f64,
    vy0: f64,
    x1: f64,
    y1: f64,
    vx1: f64,
    vy1: f64,
    default: f64,
) -> Option<(f64, f64)> {
    let d = vx1 * vy0 - vx0 * vy1;
    let mut x = vx1 * vy0 * x0 - vx0 * vy1 * x1 - vx1 * vx0 * y0 + vx0 * vx1 * y1;
    let mut y = vy1 * vy0 * x0 - vy0 * vy1 * x1 - vy1 * vx0 * y0 + vy0 * vx1 * y1;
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
    Some((x, y))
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
        let (x, y) = calc_intersection(19., 13., -2., 1., 18., 19., -1., -1., 10.).unwrap();
        assert!(approx_eq!(f64, x, 14.333, epsilon = 1e-3));
        assert!(approx_eq!(f64, y, 15.333, epsilon = 1e-3));
    }

    #[test]
    fn test_calc_no_intersect() {
        let actual = calc_intersection(18., 19., -1., -1., 20., 25., -2., -2., 10.);
        assert!(actual.is_none());
    }

    #[rstest]
    #[case::intersects(
        Path::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Path::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        true,
    )]
    #[case::intersects(
        Path::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Path::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        true,
    )]
    #[case::outside(
        Path::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Path::from_str("12, 31, 28 @ -1, -2, -1").unwrap(),
        false,
    )]
    #[case::p0_in_the_past(
        Path::from_str("19, 13, 30 @ -2, 1, -2").unwrap(),
        Path::from_str("20, 19, 15 @ 1, -5, -3").unwrap(),
        false,
    )]
    #[case::parallel(
        Path::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        Path::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        false,
    )]
    #[case::outside(
        Path::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        Path::from_str("12, 31, 28 @ -1, -2, -1").unwrap(),
        false,
    )]
    #[case::both_in_the_past(
        Path::from_str("18, 19, 22 @ -1, -1, -2").unwrap(),
        Path::from_str("20, 19, 15 @ 1, -5, -3").unwrap(),
        false,
    )]
    #[case::outside(
        Path::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        Path::from_str("12, 31, 28 @ -1, -2, -1").unwrap(),
        false,
    )]
    #[case::p1_in_the_past(
        Path::from_str("20, 25, 34 @ -2, -2, -4").unwrap(),
        Path::from_str("20, 19, 15 @ 1, -5, -3").unwrap(),
        false,
    )]
    fn test_intersect(#[case] p0: Path, #[case] p1: Path, #[case] expected: bool) {
        let actual = intersect(&p0, &p1, 7., 27.);
        assert_eq!(actual, expected);
    }
}
