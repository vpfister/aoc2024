use anyhow::{anyhow, Result};
use itertools::{chain, repeat_n, Itertools};
use memoize::memoize;
use phf::phf_map;
use std::iter::once;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    let keyboards =
        Vec::<&Keyboard>::from_iter(once(&NUMERIC_KB).chain(repeat_n(&DIRECTIONAL_KB, 2)));
    solve_for_keyboards(data, &keyboards)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    let keyboards =
        Vec::<&Keyboard>::from_iter(once(&NUMERIC_KB).chain(repeat_n(&DIRECTIONAL_KB, 25)));
    solve_for_keyboards(data, &keyboards)
}

//=====================================================

type Keyboard = phf::Map<char, (usize, usize)>;

/// solve the problem (part 1 && 2) for a given keyboard setup
fn solve_for_keyboards(data: &str, keyboards: &Vec<&Keyboard>) -> Result<String> {
    let res = data
        .lines()
        .map(|line| compute_global_complexity(line, &keyboards))
        .collect::<Result<Vec<_>>>()?
        .iter()
        .sum::<u64>();
    Ok(format!("{res}"))
}

/// compute the complexity sum over all codes
fn compute_global_complexity(data: &str, keyboards: &[&Keyboard]) -> Result<u64> {
    Ok(data
        .lines()
        .map(|line| compute_complexity(line, keyboards))
        .collect::<Result<Vec<_>>>()?
        .iter()
        .sum::<u64>())
}

/// compute the complexity for one code
fn compute_complexity(s: &str, keyboards: &[&Keyboard]) -> Result<u64> {
    let seq = s.chars().collect::<Vec<_>>();
    let len = find_shortest_moves_length(&seq, &keyboards) as u64;
    let val = &s[0..s.len() - 1];
    let val = val.parse::<u64>()?;
    Ok(len * val)
}

#[memoize(Ignore: keyboards, Capacity: 128)]
fn do_find_shortest_move_length(
    start: char,
    end: char,
    rec_level: usize,
    keyboards: &[&Keyboard],
) -> usize {
    assert_eq!(rec_level, keyboards.len());
    let keyboard = keyboards[0];
    let all_seq = find_required_moves(&start, &end, keyboard).unwrap();
    if keyboards.len() == 1 {
        all_seq[0].len()
    } else {
        all_seq
            .iter()
            .map(|sub| find_shortest_moves_length(&sub, &keyboards[1..]))
            .min()
            .unwrap()
    }
}

/// find the possible sequences of moves required to go from start to end
/// return a vec of vec of chars
fn find_required_moves(start: &char, end: &char, keyboard: &Keyboard) -> Result<Vec<Vec<char>>> {
    let (current_row, current_col) = *keyboard
        .get(&start)
        .ok_or(anyhow!("start key not found: {start}"))?;
    let (row, col) = *keyboard
        .get(&end)
        .ok_or(anyhow!("end key not found: {end}"))?;
    let row_diff = usize::abs_diff(row, current_row);
    let col_diff = usize::abs_diff(col, current_col);
    let row_char = if row > current_row { 'v' } else { '^' };
    let col_char = if col > current_col { '>' } else { '<' };
    if row_diff != 0 && col_diff != 0 {
        let col_first = chain!(
            repeat_n(col_char, col_diff),
            repeat_n(row_char, row_diff),
            once('A')
        )
        .collect::<Vec<_>>();
        let row_first = chain!(
            repeat_n(row_char, row_diff),
            repeat_n(col_char, col_diff),
            once('A')
        )
        .collect::<Vec<_>>();
        if let Some((bad_row, bad_col)) = keyboard.get(&' ') {
            let mut out: Vec<Vec<char>> = Vec::new();
            if (current_row, col) != (*bad_row, *bad_col) {
                out.push(col_first);
            }
            if (row, current_col) != (*bad_row, *bad_col) {
                out.push(row_first);
            }
            Ok(out)
        } else {
            Ok(vec![row_first, col_first])
        }
    } else {
        Ok(vec![chain!(
            repeat_n(row_char, row_diff),
            repeat_n(col_char, col_diff),
            once('A')
        )
        .collect::<Vec<_>>()])
    }
}

/// find the length of the shortest sequence of moves by recursively unrolling
fn find_shortest_moves_length(seq: &Vec<char>, keyboards: &[&Keyboard]) -> usize {
    once('A')
        .chain(seq.into_iter().cloned())
        .tuple_windows()
        .map(|(previous, next)| {
            do_find_shortest_move_length(previous, next, keyboards.len(), keyboards)
        })
        .sum::<usize>()
}

static NUMERIC_KB: Keyboard = phf_map! {
        '7' => (0, 0),
        '8' => (0, 1),
        '9' => (0, 2),
        '4' => (1, 0),
        '5' => (1, 1),
        '6' => (1, 2),
        '1' => (2, 0),
        '2' => (2, 1),
        '3' => (2, 2),
        ' ' => (3, 0),
        '0' => (3, 1),
        'A' => (3, 2),
};

static DIRECTIONAL_KB: Keyboard = phf_map! {
        ' ' => (0, 0),
        '^' => (0, 1),
        'A' => (0, 2),
        '<' => (1, 0),
        'v' => (1, 1),
        '>' => (1, 2),
};

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "126384");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "154115708116294");
    }

    //============================================================= iternal

    #[rstest]
    #[case("029A", 68 * 29)]
    #[case("980A", 60 * 980)]
    #[case("179A", 68 * 179)]
    #[case("456A", 64 * 456)]
    #[case("379A", 64 * 379)]
    fn test_complexity(#[case] code: &str, #[case] expected: u64) {
        let keyboards = get_keyboards("NDD");
        assert_eq!(compute_complexity(code, &keyboards).unwrap(), expected);
    }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_21_test_input.txt").unwrap()
    }

    fn get_keyboards(kb: &str) -> Vec<&Keyboard> {
        let keyboards = kb
            .chars()
            .map(|k| match k {
                'N' => &NUMERIC_KB,
                _ => &DIRECTIONAL_KB,
            })
            .collect::<Vec<_>>();
        keyboards
    }
}
