use anyhow::{anyhow, Result};
use std::collections::VecDeque;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let data = data
        .trim()
        .lines()
        .take(1)
        .next()
        .ok_or(anyhow!("bad input format: need 1 line"))?;

    let mut blocks = parse_file_map(data)?;
    let blocks = compact_files(&mut blocks);
    let mut result: u64 = 0;
    let mut pos = 0;
    for block in blocks.iter() {
        let (partial_sum, new_pos) = block.checksum(pos);
        result += partial_sum;
        pos = new_pos;
    }
    Ok(result as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(0_i64)
}

#[derive(Debug, PartialEq)]
enum Block {
    File { id: usize, size: usize },
    Space(usize),
}

impl Block {
    fn file(id: usize, size: usize) -> Block {
        Block::File { id, size }
    }

    #[allow(dead_code)]
    // used in tests
    fn space(size: usize) -> Block {
        Block::Space(size)
    }

    fn checksum(&self, initial_pos: usize) -> (u64, usize) {
        match self {
            Block::File { id, size } => {
                let cs = (initial_pos..initial_pos + size)
                    .map(|pos| (*id as u64) * (pos as u64))
                    .sum();
                let pos = initial_pos + size;
                (cs, pos)
            }
            Block::Space(_) => (0, initial_pos),
        }
    }
}

fn parse_file_map(s: &str) -> Result<VecDeque<Block>> {
    s.char_indices()
        .filter_map(|(id, c)| {
            if let Some(size) = c.to_digit(10) {
                if size > 0 {
                    if id % 2 == 0 {
                        Some(Ok(Block::File {
                            id: (id / 2) as usize,
                            size: size as usize,
                        }))
                    } else {
                        Some(Ok(Block::Space(size as usize)))
                    }
                } else {
                    None
                }
            } else {
                Some(Err(anyhow!("bad character '{c}' at position {id}")))
            }
        })
        .collect::<Result<VecDeque<_>>>()
}

fn compact_files(map: &mut VecDeque<Block>) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::with_capacity(map.len());
    while let Some(left) = map.pop_front() {
        match left {
            Block::File { id, size } => {
                blocks.push(Block::file(id, size));
            }
            Block::Space(space_available) => {
                while let Some(right) = map.pop_back() {
                    if let Block::File { id, size } = right {
                        if space_available == size {
                            blocks.push(Block::file(id, size));
                        } else if space_available > size {
                            blocks.push(Block::file(id, size));
                            map.push_front(Block::Space(space_available - size))
                        } else if space_available < size {
                            blocks.push(Block::file(id, space_available));
                            map.push_back(Block::file(id, size - space_available))
                        } else {
                            unreachable!();
                        }
                        break;
                    }
                }
            }
        }
    }
    // fix the special case where the last file appears in 2 blocks
    let n = blocks.len();
    if n >= 2 {
        if let Block::File {
            id: id_last,
            size: size_last,
        } = blocks[n - 1]
        {
            if let Block::File {
                id: id_prev,
                size: size_prev,
            } = blocks[n - 2]
            {
                if id_last == id_prev {
                    blocks.pop();
                    blocks[n - 2] = Block::file(id_last, size_last + size_prev);
                }
            }
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_09_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 1928);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[test]
    fn test_parse_file_map() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = parse_file_map(data.as_str()).unwrap();
        assert_eq!(
            map,
            vec![
                Block::file(0, 2),
                Block::space(3),
                Block::file(1, 3),
                Block::space(3),
                Block::file(2, 1),
                Block::space(3),
                Block::file(3, 3),
                Block::space(1),
                Block::file(4, 2),
                Block::space(1),
                Block::file(5, 4),
                Block::space(1),
                Block::file(6, 4),
                Block::space(1),
                Block::file(7, 3),
                Block::space(1),
                Block::file(8, 4),
                Block::file(9, 2),
            ]
        );
    }

    #[test]
    fn test_compact_file() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let mut map = parse_file_map(data.as_str()).unwrap();
        let actual = compact_files(&mut map);
        assert_eq!(
            actual,
            vec![
                Block::file(0, 2),
                Block::file(9, 2),
                Block::file(8, 1),
                Block::file(1, 3),
                Block::file(8, 3),
                Block::file(2, 1),
                Block::file(7, 3),
                Block::file(3, 3),
                Block::file(6, 1),
                Block::file(4, 2),
                Block::file(6, 1),
                Block::file(5, 4),
                Block::file(6, 2),
            ]
        );
    }

    #[rstest]
    #[case(Block::file(0, 2), 0, 0, 2)]
    #[case(Block::file(9, 2), 2, 45, 4)]
    #[case(Block::file(8, 1), 4, 32, 5)]
    #[case(Block::space(3), 2, 0, 2)]
    fn test_checksum(
        #[case] block: Block,
        #[case] initial_pos: usize,
        #[case] expected_sum: u64,
        #[case] expected_pos: usize,
    ) {
        let actual = block.checksum(initial_pos);
        assert_eq!(actual, (expected_sum, expected_pos))
    }
}
