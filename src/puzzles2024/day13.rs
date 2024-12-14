use anyhow::Result;
use regex::Regex;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let result = read_data(data)?
        .iter()
        .filter_map(|machine| machine.solve())
        .filter(|(a, b)| a < &100 && b < &100)
        .map(|(a, b)| 3 * a + 1 * b)
        .sum::<u64>();
    Ok(result as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    let result = read_data(data)?
        .iter()
        .filter_map(|machine| machine.with_new_coordinates().solve())
        .map(|(a, b)| 3 * a + 1 * b)
        .sum::<u64>();
    Ok(result as i64)
}

//=====================================================

fn read_data(s: &str) -> Result<Vec<Machine>> {
    let re = Regex::new(
        r"Button A: X\+(?P<ax>\d+), Y\+(?P<ay>\d+)
Button B: X\+(?P<bx>\d+), Y\+(?P<by>\d+)
Prize: X=(?P<x>\d+), Y=(?P<y>\d+)",
    )?;
    re.captures_iter(s)
        .map(|c| {
            Ok(Machine {
                ax: c["ax"].parse::<u64>()?,
                ay: c["ay"].parse::<u64>()?,
                bx: c["bx"].parse::<u64>()?,
                by: c["by"].parse::<u64>()?,
                x: c["x"].parse::<u64>()?,
                y: c["y"].parse::<u64>()?,
            })
        })
        .collect::<Result<Vec<_>>>()
}

#[derive(Debug, PartialEq)]
struct Machine {
    ax: u64,
    ay: u64,
    bx: u64,
    by: u64,
    x: u64,
    y: u64,
}

impl Machine {
    fn solve(&self) -> Option<(u64, u64)> {
        let (x, y) = find_solution_system(
            self.ax as i64,
            self.bx as i64,
            self.x as i64,
            self.ay as i64,
            self.by as i64,
            self.y as i64,
        )?;
        Some((x as u64, y as u64))
    }

    fn with_new_coordinates(&self) -> Machine {
        Machine {
            ax: self.ax,
            ay: self.ay,
            bx: self.bx,
            by: self.by,
            x: self.x + 10000000000000,
            y: self.y + 10000000000000,
        }
    }
}

fn find_solution_system(
    a1: i64,
    b1: i64,
    c1: i64,
    a2: i64,
    b2: i64,
    c2: i64,
) -> Option<(i64, i64)> {
    let (sx1, tx1, sy1, ty1) = get_equation(a1, b1, c1)?;
    let (sx2, tx2, sy2, ty2) = get_equation(a2, b2, c2)?;
    solve_system(sx1, tx1, sy1, ty1, sx2, tx2, sy2, ty2)
}
fn get_equation(a: i64, b: i64, c: i64) -> Option<(i64, i64, i64, i64)> {
    let (d, u, v) = gcd_bezout(a, b);
    if d == 1 {
        Some((u * c, b, v * c, -a))
    } else if c % d == 0 {
        get_equation(a / d, b / d, c / d)
    } else {
        None
    }
}

fn solve_system(
    a1: i64,
    b1: i64,
    c1: i64,
    d1: i64,
    a2: i64,
    b2: i64,
    c2: i64,
    d2: i64,
) -> Option<(i64, i64)> {
    let q = d2 * b1 - b2 * d1;
    if q == 0 {
        // maybe we should accept the case with infinite solutions here, when
        // d2*a2 - b2*c2 == d2*a1 - b2*c1
        return None;
    }
    let k = d2 * (a2 - a1) - b2 * (c2 - c1);
    let h = d1 * (a2 - a1) - b1 * (c2 - c1);
    if k % q != 0 || h % q != 0 {
        return None;
    }
    assert_eq!(k % q, 0, "k={k}, q={q}, k % q={}", k % q);
    assert_eq!(h % q, 0, "h={h}, q={q}, h % q={}", h % q);
    let k = k / q;
    let h = h / q;
    let x = a1 + b1 * k;
    let y = c2 + d2 * h;

    assert_eq!(a1 + b1 * k, a2 + b2 * h);
    assert_eq!(c1 + d1 * k, c2 + d2 * h);
    Some((x, y))
}

/// compute the greatest common divisor (GCD) and the bezout coefficients
/// such that a * u + b * v = GCD(a, b)
fn gcd_bezout(a: i64, b: i64) -> (i64, i64, i64) {
    fn inner(r0: i64, u0: i64, v0: i64, r1: i64, u1: i64, v1: i64) -> (i64, i64, i64) {
        if r1 == 0 {
            (r0, u0, v0)
        } else {
            let q = r0 / r1;
            inner(r1, u1, v1, r0 - q * r1, u0 - q * u1, v0 - q * v1)
        }
    }

    if b > a {
        let (r, v, u) = gcd_bezout(b, a);
        (r, u, v)
    } else if b == 0 {
        (a, 1, 0)
    } else {
        inner(a, 1, 0, b, 0, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test(data: String) {
        assert_eq!(solve(&data).unwrap(), 480);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), 875318608908);
    }

    //============================================================= iternal

    #[rstest]
    fn test_read_data(data: String) {
        let machines = read_data(&data).unwrap();
        assert_eq!(machines.len(), 4);
        assert_eq!(
            machines[0],
            Machine {
                ax: 94,
                ay: 34,
                bx: 22,
                by: 67,
                x: 8400,
                y: 5400
            }
        )
    }

    #[rstest]
    #[case::simple(18, 12, 6, 1, -1)]
    #[case::primes(18, 5, 1, 2, -7)]
    #[case::b_gt_a(5, 18, 1, -7, 2)]
    #[case::a_zero(0, 5, 5, 0, 1)]
    #[case::b_zero(5, 0, 5, 1, 0)]
    #[case::ex3a(17, 86, 1, -5, 1)]
    #[case(37, 37, 37, 0, 1)]
    fn test_gcd_bezout(
        #[case] a: i64,
        #[case] b: i64,
        #[case] expected_d: i64,
        #[case] expected_u: i64,
        #[case] expected_v: i64,
    ) {
        assert_eq!(gcd_bezout(a, b), (expected_d, expected_u, expected_v));
    }

    #[rstest]
    #[case::ex1(0, Some((80, 40)))]
    #[case::ex2(1, None)]
    #[case::ex3(2, Some((38, 86)))]
    #[case::ex4(3, None)]
    fn test_machine_solve(#[case] id: usize, #[case] expected: Option<(u64, u64)>, data: String) {
        let res = read_data(&data).unwrap()[id].solve();
        assert_eq!(res, expected);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_13_test_input.txt").unwrap()
    }
}
