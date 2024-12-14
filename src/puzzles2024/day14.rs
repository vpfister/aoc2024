use anyhow::{anyhow, Error, Result};
use derive_new::new;
use itertools::{repeat_n, Itertools};
use regex::Regex;

pub fn solve(data: &str) -> Result<i64> {
    Ok(calc_score(&load_data(&data)?, 100, 101, 103))
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    let grid_x = 101;
    let grid_y = 103;
    let points = load_data(&data)?;
    let mut max_e: f64 = 0.;
    let mut max_t: usize = 0;

    for t in 0..10000 {
        let points_pred = move_forward(&points, t, grid_x, grid_y);
        let e = points_entropy(&points_pred, grid_x, grid_y);

        if e > max_e {
            max_e = e;
            max_t = t;
            println!(" e={e}, max_e={max_e}, max_t={max_t}");
        }
    }
    if max_t > 0 {
        let points_pred = move_forward(&points, max_t, grid_x, grid_y);
        println!(
            "\nt={max_t}\n{}\n",
            show_points(points_pred, grid_x, grid_y)
        );
        Ok(max_t as i64)
    } else {
        Err(anyhow!("time not found"))
    }
}

fn move_forward(points: &Vec<Point>, t: usize, grid_x: usize, grid_y: usize) -> Vec<Point> {
    let points_pred = points
        .iter()
        .map(|p| p.predict(t as i64).wrap(grid_x as i64, grid_y as i64))
        .collect::<Vec<_>>();
    points_pred
}
//=====================================================

fn points_entropy(points: &Vec<Point>, grid_x: usize, grid_y: usize) -> f64 {
    // we could compute an entropy on binomial assumptions
    // instead we compute the ma number of robots in a row or in a col
    let mut count_by_x: Vec<usize> = Vec::from_iter(repeat_n(0, grid_x));
    let mut count_by_y: Vec<usize> = Vec::from_iter(repeat_n(0, grid_y));
    for p in points {
        count_by_x[p.x as usize] += 1;
        count_by_y[p.y as usize] += 1;
    }
    (count_by_x.into_iter().max().unwrap() as f64) / (grid_x as f64)
        + (count_by_y.into_iter().max().unwrap() as f64) / (grid_y as f64)
}

fn show_points(points: Vec<Point>, grid_x: usize, grid_y: usize) -> String {
    let mut s: Vec<char> = Vec::from_iter(repeat_n(' ', grid_x * grid_y));
    for point in points {
        let loc: usize = (point.x as usize) + (point.y as usize) * grid_x;
        s[loc] = '*'
    }
    s.iter()
        .chunks(grid_x)
        .into_iter()
        .map(|line| line.collect::<String>())
        .join("\n")
}

fn calc_score(data: &Vec<Point>, t: i64, grid_x: usize, grid_y: usize) -> i64 {
    let points = data
        .iter()
        .map(|p| p.predict(t).wrap(grid_x as i64, grid_y as i64))
        .collect::<Vec<_>>();
    let q = count_points_by_quadrant(points, grid_x, grid_y);
    println!("q={:?}", q);
    q.iter().product::<usize>() as i64
}
#[derive(new, Debug, PartialEq, Clone)]
struct Point {
    x: i64,
    y: i64,
    vx: i64,
    vy: i64,
}

impl Point {
    fn predict(&self, t: i64) -> Point {
        Point::new(self.x + t * self.vx, self.y + t * self.vy, self.vx, self.vy)
    }

    fn wrap(&self, grid_x: i64, grid_y: i64) -> Point {
        Point::new(wrap(self.x, grid_x), wrap(self.y, grid_y), self.vx, self.vy)
    }
}

fn wrap(x: i64, range: i64) -> i64 {
    ((x % range) + range) % range
}

fn load_data(s: &str) -> Result<Vec<Point>, Error> {
    let re = Regex::new(r"p=(?<x>-?\d+),(?<y>-?\d+) v=(?<vx>-?\d+),(?<vy>-?\d+)")?;
    re.captures_iter(s)
        .map(|c| {
            Ok(Point::new(
                c["x"].parse()?,
                c["y"].parse()?,
                c["vx"].parse()?,
                c["vy"].parse()?,
            ))
        })
        .collect::<Result<Vec<_>>>()
}

fn count_points_by_quadrant(points: Vec<Point>, grid_x: usize, grid_y: usize) -> [usize; 4] {
    let mut count: [usize; 4] = [0, 0, 0, 0];
    let mid_x = (grid_x - 1) / 2;
    let mid_y = (grid_y - 1) / 2;
    for p in points {
        let x = p.x as usize;
        let y = p.y as usize;
        let i: usize;
        if (x < mid_x) && (y < mid_y) {
            i = 0;
        } else if (x > mid_x) && (y < mid_y) {
            i = 1;
        } else if (x < mid_x) && (y > mid_y) {
            i = 2;
        } else if (x > mid_x) && (y > mid_y) {
            i = 3;
        } else {
            continue;
        }
        count[i] += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;
    #[rstest]
    #[case::first()]
    fn test_read_data(data: String) {
        let data = load_data(&data).unwrap();
        assert_eq!(data.len(), 12);
        assert_eq!(data[3].vy, -1);
    }

    #[rstest]
    #[case::first(0, 2, 4)]
    #[case::move_1(1, 4, 1)]
    #[case::move_2(2, 6, 5)]
    #[case::move_3(3, 8, 2)]
    #[case::move_4(4, 10, 6)]
    #[case::move_5(5, 1, 3)]
    fn test_point_warp(#[case] t: i64, #[case] expected_x: i64, #[case] expected_y: i64) {
        let point = Point::new(2, 4, 2, -3).predict(t).wrap(11, 7);
        assert_eq!(point, Point::new(expected_x, expected_y, 2, -3));
    }

    #[rstest]
    fn test_count_points_by_quadrant(points: Vec<Point>) {
        assert_eq!(
            count_points_by_quadrant(
                points
                    .iter()
                    .map(|point| point.predict(100).wrap(11, 7))
                    .collect::<Vec<_>>(),
                11,
                7
            ),
            [1, 3, 4, 1]
        );
    }

    #[rstest]
    fn test_calc_score(points: Vec<Point>) {
        assert_eq!(calc_score(&points, 100, 11, 7), 12);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_14_test_input.txt").unwrap()
    }

    #[fixture]
    fn points(data: String) -> Vec<Point> {
        load_data(&data).unwrap()
    }
}
