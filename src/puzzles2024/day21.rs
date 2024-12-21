use anyhow::{anyhow, Result};
use itertools::{repeat_n, Itertools};
use std::collections::BTreeMap;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    Ok("".to_string())
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    Ok("".to_string())
}

//=====================================================

type Keyboard = BTreeMap<char, (usize, usize)>;

fn get_moves(target: &str, keyboard: &Keyboard, start: char) -> Result<String> {
    let (mut current_row, mut current_col) = keyboard
        .get(&start)
        .ok_or(anyhow!("start key not found: {start}"))?;
    let mut out = Vec::<char>::new();
    for c in target.chars() {
        let (row, col) = *keyboard.get(&c).ok_or(anyhow!("key not found: {c}"))?;
        if col > current_col {
            out.extend(repeat_n('>', col - current_col));
        } else if current_col > col {
            out.extend(repeat_n('<', current_col - col));
        }
        if row > current_row {
            out.extend(repeat_n('v', row - current_row));
        } else if current_row > row {
            out.extend(repeat_n('^', current_row - row));
        }
        out.push('A');
        current_row = row;
        current_col = col;
    }
    Ok(out.iter().collect::<String>())
}

fn get_sequence(s: &str) -> Result<String> {
    let seq = get_moves(s, &numeric(), 'A')?;
    println!("1: {seq}");
    let seq = get_moves(&seq, &directional(), 'A')?;
    println!("2: {seq}");
    let seq = get_moves(&seq, &directional(), 'A')?;
    println!("3: {seq}");
    Ok(seq)
}

fn complexity(s: &str) -> Result<u64> {
    let seq = get_moves(s, &numeric(), 'A')?;
    let seq = get_moves(&seq, &directional(), 'A')?;
    let seq = get_moves(&seq, &directional(), 'A')?;
    let len = seq.len() as u64;
    let val = &s[0..s.len() - 1];
    let val = val.parse::<u64>()?;
    Ok(len * val)
}

fn numeric() -> Keyboard {
    Keyboard::from([
        ('7', (0, 0)),
        ('8', (0, 1)),
        ('9', (0, 2)),
        ('4', (1, 0)),
        ('5', (1, 1)),
        ('6', (1, 2)),
        ('1', (2, 0)),
        ('2', (2, 1)),
        ('3', (2, 2)),
        ('0', (3, 1)),
        ('A', (3, 2)),
    ])
}

fn directional() -> Keyboard {
    Keyboard::from([
        ('^', (0, 1)),
        ('A', (0, 2)),
        ('<', (1, 0)),
        ('v', (1, 1)),
        ('>', (1, 2)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "");
    }

    //============================================================= iternal

    #[rstest]
    #[case::example_1("029A", "<A^A>^^AvvvA")]
    fn test_get_moves_numeric(#[case] target: &str, #[case] expected: &str) {
        assert_eq!(get_moves(target, &numeric(), 'A').unwrap(), expected);
    }

    #[rstest]
    #[case::second_robot(
        "v<<A>>^A<A>AvA<^AA>A<vAAA>^A",
        "<vA<AA>>^AvAA<^A>A<v<A>>^AvA^A<vA>^A<v<A>^A>AAvA^A<v<A>A>^AAAvA<^A>A"
    )]
    #[case::first_robot("<A^A>^^AvvvA", "v<<A>>^A<A>AvA<^AA>A<vAAA>^A")]
    fn test_get_moves_directional(#[case] target: &str, #[case] expected: &str) {
        let actual = get_moves(target, &directional(), 'A').unwrap();
        assert_eq!(actual, normalize(expected));
    }

    #[rstest]
    #[case::example_029a("029A", "<vA<AA>>^AvAA<^A>A<v<A>>^AvA^A<vA>^A<v<A>^A>AAvA^A<v<A>A>^AAAvA<^A>A")]
    // #[case::example_980a("980A", "<v<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A")]
    // #[case("179A", "<v<A>>^A<vA<A>>^AAvAA<^A>A<v<A>>^AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A")]
    // #[case("456A", "<v<A>>^AA<vA<A>>^AAvAA<^A>A<vA>^A<A>A<vA>^A<A>A<v<A>A>^AAvA<^A>A")]
    // #[case("379A", "<v<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A")]
    fn test_get_sequence(#[case] code: &str, #[case] expected: &str) {
        let actual = get_sequence(code).unwrap();
        assert_eq!(normalize(&actual), normalize(expected));
    }

    // #[rstest]
    // #[case("029A", 68 * 29)]
    // #[case("980A", 60 * 980)]
    // #[case("179A", 68 * 179)]
    // fn test_complexity(#[case] code: &str, #[case] expected: u64) {
    //     assert_eq!(complexity(code).unwrap(), expected);
    // }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_20_test_input.txt").unwrap()
    }

    fn normalize(s: &str) -> String {
        s.split("A")
            .map(|seq| {
                let mut buf = seq.chars().collect::<Vec<_>>();
                buf.sort();
                buf.iter().collect::<String>()
            })
            .join("A")
    }
}
