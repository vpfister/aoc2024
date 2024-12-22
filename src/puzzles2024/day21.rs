use anyhow::{anyhow, Result};
use itertools::{chain, repeat_n, Itertools};
use memoize::memoize;
use phf::phf_map;
use std::collections::BTreeMap;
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

fn solve_for_keyboards(data: &str, keyboards: &Vec<&Keyboard>) -> Result<String> {
    let res = data
        .lines()
        .map(|line| compute_global_complexity(line, &keyboards))
        .collect::<Result<Vec<_>>>()?
        .iter()
        .sum::<u64>();
    Ok(format!("{res}"))
}

//=====================================================

type Keyboard = phf::Map<char, (usize, usize)>;

fn compute_global_complexity(data: &str, keyboards: &[&Keyboard]) -> Result<u64> {
    Ok(data
        .lines()
        .map(|line| compute_complexity(line, keyboards))
        .collect::<Result<Vec<_>>>()?
        .iter()
        .sum::<u64>())
}

fn compute_complexity(s: &str, keyboards: &[&Keyboard]) -> Result<u64> {
    let seq = s.chars().collect::<Vec<_>>();
    let len = find_shortest_moves_length(&seq, &keyboards) as u64;
    let val = &s[0..s.len() - 1];
    let val = val.parse::<u64>()?;
    Ok(len * val)
}

/// find the shortest sequence of unrolled moves between start and end (recursively)
/// the keyboard stack determines the keyboard used by recursion level
fn find_shortest_move(start: char, end: char, keyboards: &[&Keyboard]) -> Result<Vec<char>> {
    let res = do_find_shortest_move(start, end, keyboards.len(), keyboards);
    Ok(res)
}

// #[memoize(Ignore: keyboards, Capacity: 128)]
fn do_find_shortest_move(
    start: char,
    end: char,
    rec_level: usize,
    keyboards: &[&Keyboard],
) -> Vec<char> {
    assert_eq!(rec_level, keyboards.len());
    // if let Some(cached) = cache.get(&(start, end, keyboards.len())) {
    //     return Ok(cached.clone());
    // }

    // println!("    [{}] {start} -> {end}", keyboards.len());
    let keyboard = keyboards[0];
    let all_seq = find_required_moves(&start, &end, keyboard).unwrap();

    if keyboards.len() == 1 {
        all_seq[0].clone()
    } else {
        // println!(
        //     "{}[{}] {start} - {end}:   {:?}",
        //     "    ".repeat(3 - keyboards.len()),
        //     keyboards.len(),
        //     all_seq
        //         .iter()
        //         .map(|v| v.into_iter().collect::<String>())
        //         .collect::<Vec<_>>()
        // );
        let unrolled_subs = all_seq
            .iter()
            .map(|sub| find_shortest_moves(&sub, &keyboards[1..]))
            .collect::<Result<Vec<_>>>()
            .unwrap();
        // for (sub, unrolled) in all_seq.iter().zip(unrolled_subs.iter()) {
        //     println!(
        //         "{}[{}] {start} - {end}:     *** {}: {:3} {}",
        //         "    ".repeat(3 - keyboards.len()),
        //         keyboards.len(),
        //         sub.iter().collect::<String>(),
        //         unrolled.len(),
        //         unrolled.into_iter().collect::<String>(),
        //     );
        // }
        // let unrolled_subs = subs
        //     .iter()
        //     .map(|sub| sub.iter().cloned().chain(once('A')).collect::<Vec<_>>())
        //     .map(|sub| find_shortest_moves(&sub, &keyboards[1..]))
        //     .collect::<Result<Vec<_>>>()?;
        let min_len = unrolled_subs
            .iter()
            .map(|sub| sub.len())
            .min()
            .ok_or(anyhow!(
                "no sub-sequence for '{start}' -> '{end}' (k={})",
                keyboards.len()
            ))
            .unwrap();
        let seq = unrolled_subs
            .into_iter()
            .filter(|sub| sub.len() == min_len)
            .next()
            .unwrap();
        // cache.insert((start, end, keyboards.len()), seq.clone());
        seq
    }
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

/// find the shortest sequence of moves by recursively unrolling
fn find_shortest_moves(seq: &Vec<char>, keyboards: &[&Keyboard]) -> Result<Vec<char>> {
    if keyboards.len() > 1 {
        // println!(
        //     "{}({}) \"{}\"",
        //     "    ".repeat(3 - keyboards.len()),
        //     keyboards.len(),
        //     seq.iter().collect::<String>()
        // );
    }

    let result = once('A')
        .chain(seq.into_iter().cloned())
        .tuple_windows()
        .map(|(previous, next)| find_shortest_move(previous, next, keyboards))
        .flat_map(|result| match result {
            Ok(vec) => vec.into_iter().map(|c| Ok(c)).collect(),
            Err(err) => vec![Err(err)],
        })
        .collect::<Result<Vec<_>>>();
    if let Ok(result) = result {
        // let z = simulate_moves(&result.clone(), keyboards);
        // assert_eq!(&z, seq);
        Ok(result)
    } else {
        result
    }
}

fn find_shortest_moves_length(seq: &Vec<char>, keyboards: &[&Keyboard]) -> usize {
    once('A')
        .chain(seq.into_iter().cloned())
        .tuple_windows()
        .map(|(previous, next)| {
            do_find_shortest_move_length(previous, next, keyboards.len(), keyboards)
        })
        .sum::<usize>()
}

struct KeyBoardSim {
    row: usize,
    col: usize,
    keys_index: BTreeMap<(usize, usize), char>,
}

impl KeyBoardSim {
    fn new(keys: &Keyboard) -> KeyBoardSim {
        let (row, col) = keys.get(&'A').unwrap();
        let keys_index = keys
            .into_iter()
            .map(|(c, (row, col))| ((*row, *col), *c))
            .collect::<BTreeMap<(usize, usize), char>>();
        KeyBoardSim {
            row: *row,
            col: *col,
            // keys,
            keys_index,
        }
    }

    fn apply(&mut self, c: char) -> Option<char> {
        match c {
            '^' => self.row -= 1,
            'v' => self.row += 1,
            '>' => self.col += 1,
            '<' => self.col -= 1,
            'A' => {
                return Some(*self.keys_index.get(&(self.row, self.col)).unwrap());
            }
            _ => {}
        }
        // if self.keys_index.get(&(self.col, self.row)).unwrap_or(&' ') == &' ' {
        //     panic!("reached empty key!")
        // }
        None
    }
}

fn simulate_moves(seq: &Vec<char>, keyboards: &[&Keyboard]) -> Vec<char> {
    let mut ks = keyboards
        .iter()
        .cloned()
        .rev()
        .map(|k| KeyBoardSim::new(k))
        .collect::<Vec<_>>();
    let mut out = Vec::<char>::new();
    for c in seq {
        let mut current = Some(*c);
        for k in ks.iter_mut() {
            if let Some(x) = current {
                current = k.apply(x);
            } else {
                break;
            }
        }
        if let Some(current) = current {
            out.push(current);
        }
    }
    out
}

fn complexity(s: &str) -> Result<u64> {
    let keyboards = [&NUMERIC_KB, &DIRECTIONAL_KB, &DIRECTIONAL_KB];
    let seq = s.chars().collect::<Vec<_>>();
    let seq = find_shortest_moves(&seq, &keyboards)?;
    let len = seq.len() as u64;
    let val = &s[0..s.len() - 1];
    let val = val.parse::<u64>()?;
    Ok(len * val)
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

    // #[rstest]
    // fn test_part2(data: String) {
    //     assert_eq!(solve2(data.as_str()).unwrap(), "");
    // }

    //============================================================= iternal

    #[rstest]
    #[case::example_029a(
        "029A",
        "<vA<AA>>^AvAA<^A>A<v<A>>^AvA^A<vA>^A<v<A>^A>AAvA^A<v<A>A>^AAAvA<^A>A"
    )]
    #[case::example_980a("980A", "<v<A>>^AAAvA^A<vA<AA>>^AvAA<^A>A<v<A>A>^AAAvA<^A>A<vA>^A<A>A")]
    #[case::example_179a(
        "179A",
        "<v<A>>^A<vA<A>>^AAvAA<^A>A<v<A>>^AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A"
    )]
    #[case::example_456aa(
        "456A",
        "<v<A>>^AA<vA<A>>^AAvAA<^A>A<vA>^A<A>A<vA>^A<A>A<v<A>A>^AAvA<^A>A"
    )]
    #[case(
        "379A",
        "<v<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A"
    )]
    fn test_find_shortest_moves(#[case] code: &str, #[case] expected: &str) {
        let vec = code.chars().collect::<Vec<_>>();
        let kb = get_keyboards("NDD");
        let result = find_shortest_moves(&vec, &kb).unwrap();
        let simulated = simulate_moves(&result, &kb).iter().collect::<String>();
        let expected_simulated = simulate_moves(&expected.chars().collect::<Vec<_>>(), &kb)
            .iter()
            .collect::<String>();

        let actual = result.into_iter().collect::<String>();

        println!("{code:5}: {actual}");
        println!("       {expected}");
        assert_eq!(simulated, code);
        assert_eq!(expected_simulated, code);
        assert_eq!(actual.len(), expected.len());
    }

    #[rstest]
    #[case("029A", 68 * 29)]
    #[case("980A", 60 * 980)]
    #[case("179A", 68 * 179)]
    #[case("456A", 64 * 456)]
    #[case("379A", 64 * 379)]
    fn test_complexity(#[case] code: &str, #[case] expected: u64) {
        let keyboards = get_keyboards("NDD");
        assert_eq!(complexity(code).unwrap(), expected);
        assert_eq!(compute_complexity(code, &keyboards).unwrap(), expected);
    }

    #[rstest]
    #[case::n_a_to_0('A', '0', "N", "<A")]
    #[case::nd_a_to_0('A', '0', "ND", "v<<A>>^A")]
    #[case::ndd_a_to_0('A', '0', "NDD", "<vA<AA>>^AvAA<^A>A")]
    fn test_shortest_move(
        #[case] start: char,
        #[case] end: char,
        #[case] kb: &str,
        #[case] expected: &str,
    ) {
        let keyboards = get_keyboards(kb);
        let actual = find_shortest_move(start, end, &keyboards)
            .unwrap()
            .iter()
            .collect::<String>();
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::n_0("0", "N", "<A")]
    #[case::nd_0("0", "ND", "v<<A>>^A")]
    #[case::ndd_0("0", "NDD", "<vA<AA>>^AvAA<^A>A")]
    #[case::n_3("379A", "N", "^A<<^^A>>AvvvA")]
    #[case::nd_3("379A", "ND", "<A>Av<<AA>^AA>AvAA^A<vAAA>^A")]
    #[case::ndd_3(
        "379A",
        "NDD",
        "v<<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>Av<<A>A>^AAAvA<^A>A"
    )]
    fn test_shortest_moves(#[case] seq: &str, #[case] kb: &str, #[case] expected: &str) {
        let keyboards = get_keyboards(kb);
        let seq = seq.chars().collect::<Vec<_>>();
        let actual = find_shortest_moves(&seq, &keyboards)
            .unwrap()
            .iter()
            .collect::<String>();
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case("<A", "N", "0")]
    #[case("<A^A>^^AvvvA", "N", "029A")]
    #[case("v<<A>>^A<A>AvA<^AA>A<vAAA>^A", "ND", "029A")]
    #[case(
        "<vA<AA>>^AvAA<^A>A<v<A>>^AvA^A<vA>^A<v<A>^A>AAvA^A<v<A>A>^AAAvA<^A>A",
        "NDD",
        "029A"
    )]
    #[case(
        "<v<A>>^AAAvA^A<vA<AA>>^AvAA<^A>A<v<A>A>^AAAvA<^A>A<vA>^A<A>A",
        "NDD",
        "980A"
    )]
    #[case(
        "<v<A>>^A<vA<A>>^AAvAA<^A>A<v<A>>^AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A",
        "NDD",
        "179A"
    )]
    #[case(
        "<v<A>>^AA<vA<A>>^AAvAA<^A>A<vA>^A<A>A<vA>^A<A>A<v<A>A>^AAvA<^A>A",
        "NDD",
        "456A"
    )]
    #[case(
        "<v<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A",
        "NDD",
        "379A"
    )]
    fn test_simulate(#[case] seq: &str, #[case] kb: &'static str, #[case] expected: &str) {
        let keyboards = get_keyboards(kb);
        let seq = seq.chars().collect::<Vec<_>>();
        let actual = simulate_moves(&seq, &keyboards).iter().collect::<String>();
        assert_eq!(actual, expected);
    }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_21_test_input.txt").unwrap()
    }

    #[allow(dead_code)]
    fn normalize(s: &str) -> String {
        s.split("A")
            .map(|seq| {
                let mut buf = seq.chars().collect::<Vec<_>>();
                buf.sort();
                buf.iter().collect::<String>()
            })
            .join("A")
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
