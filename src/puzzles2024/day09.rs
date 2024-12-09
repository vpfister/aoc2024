use anyhow::{anyhow, Result};
use itertools::Itertools;
use std::collections::VecDeque;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let blocks = load_data(data)?;
    let blocks = compact_files(&blocks);
    let result = compute_checksum(blocks);
    Ok(result as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    let blocks = load_data(data)?;
    let blocks = compact_files_without_fragment(&blocks);
    let result = compute_checksum(blocks);
    Ok(result as i64)
}

//=====================================================

fn load_data(data: &str) -> Result<Vec<Block>> {
    let data = data
        .trim()
        .lines()
        .take(1)
        .next()
        .ok_or(anyhow!("bad input format: need 1 line"))?;

    let blocks = parse_file_map(data)?;
    Ok(blocks)
}

fn compute_checksum(blocks: Vec<Block>) -> u64 {
    let mut result: u64 = 0;
    let mut pos = 0;
    for block in blocks.iter() {
        let (partial_sum, new_pos) = block.checksum(pos);
        result += partial_sum;
        pos = new_pos;
    }
    result
}

#[derive(Debug, PartialEq, Clone)]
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
            Block::Space(size) => (0, initial_pos + size),
        }
    }
}

fn parse_file_map(s: &str) -> Result<Vec<Block>> {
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
        .collect::<Result<Vec<_>>>()
}

fn compact_files(map: &Vec<Block>) -> Vec<Block> {
    let mut map = VecDeque::from_iter(map.iter().cloned());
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
    // not really necessary for the checksum computation , though...
    // the result however looks cleaner (?)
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

fn compact_files_without_fragment(map: &Vec<Block>) -> Vec<Block> {
    let mut map = map.clone();
    let mut i_first_space = 0_usize;
    let mut i_last_file = map.len() - 1;

    while i_first_space < i_last_file {
        // advance first forward if needed, to reduce search time
        while i_first_space < i_last_file {
            if let Block::Space(_) = map[i_first_space] {
                break;
            }
            i_first_space += 1;
        }
        if i_first_space >= i_last_file {
            // short circuit: we're done
            log::debug!("done");
            break;
        }

        // handle last block to process
        if let Block::File { id, size } = map[i_last_file] {
            let next_space = (i_first_space..i_last_file)
                .filter_map(|i| match map[i] {
                    Block::File { .. } => None,
                    Block::Space(available_space) => {
                        if available_space >= size {
                            Some((i, available_space))
                        } else {
                            None
                        }
                    }
                })
                .next();
            if let Some((i, available_space)) = next_space {
                // we found sufficient space
                if available_space == size {
                    // exactly the same space, replace it with the file
                    map[i] = Block::file(id, size);
                    let new_index = set_to_space_and_merge(&mut map, i_last_file, size);
                    i_last_file = new_index - 1;
                } else {
                    // reduce the space and insert the file
                    map[i] = Block::Space(available_space - size);
                    let new_index = set_to_space_and_merge(&mut map, i_last_file, size);
                    i_last_file = new_index - 1;
                    map.insert(i, Block::File { id, size });
                    i_last_file += 1;
                }
            } else {
                // no space found for this file, leave it there
                i_last_file -= 1;
            }
        } else {
            // block was a space, skip it
            i_last_file -= 1;
        }
    }
    map
}

#[allow(dead_code)]
// used in tests
fn blocks_to_str(blocks: &Vec<Block>) -> String {
    blocks
        .iter()
        .map(|block| match block {
            Block::File { id, size } => id.to_string().get(0..1).unwrap().repeat(*size),
            Block::Space(size) => ".".repeat(*size),
        })
        .join("")
}

fn set_to_space_and_merge(blocks: &mut Vec<Block>, index: usize, size: usize) -> usize {
    let n = blocks.len();
    let mut new_size = size;
    let mut new_index = index;

    for _ in index + 1..n {
        match blocks[index + 1] {
            Block::Space(size) => {
                new_size += size;
                blocks.remove(index + 1);
            }
            _ => break,
        }
    }
    for i in (0..index).rev() {
        match blocks[i] {
            Block::Space(size) => {
                new_size += size;
                new_index -= 1;
                blocks.remove(i);
            }
            _ => break,
        }
    }
    blocks[new_index] = Block::Space(new_size);
    new_index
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
        assert_eq!(actual, 2858);
    }

    #[rstest]
    fn test_parse_file_map(initial_map: Vec<Block>) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let map = parse_file_map(data.as_str()).unwrap();
        assert_eq!(map, initial_map);
    }

    #[rstest]
    fn test_compact_file(compact_map: Vec<Block>) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let mut map = parse_file_map(data.as_str()).unwrap();
        let actual = compact_files(&mut map);
        assert_eq!(actual, compact_map);
    }

    #[rstest]
    #[case(Block::file(0, 2), 0, 0, 2)]
    #[case(Block::file(9, 2), 2, 45, 4)]
    #[case(Block::file(8, 1), 4, 32, 5)]
    #[case(Block::space(3), 2, 0, 5)]
    fn test_checksum(
        #[case] block: Block,
        #[case] initial_pos: usize,
        #[case] expected_sum: u64,
        #[case] expected_pos: usize,
    ) {
        let actual = block.checksum(initial_pos);
        assert_eq!(actual, (expected_sum, expected_pos))
    }

    #[rstest]
    fn test_compact_without_fragment(compact_map_without_fragments: Vec<Block>) {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let mut map = parse_file_map(data.as_str()).unwrap();
        let actual = compact_files_without_fragment(&mut map);
        assert_eq!(actual, compact_map_without_fragments);
    }

    #[test]
    fn test_compact_without_fragment_as_str() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let mut map = parse_file_map(data.as_str()).unwrap();
        let map = compact_files_without_fragment(&mut map);
        let actual = blocks_to_str(&map);
        assert_eq!(actual, "00992111777.44.333....5555.6666.....8888..");
    }

    #[rstest]
    fn test_compute_checksum(compact_map_without_fragments: Vec<Block>) {
        let actual = compute_checksum(compact_map_without_fragments);
        assert_eq!(actual, 2858);
    }

    #[test]
    fn test_set_to_space_and_merge_single() {
        let mut blocks = vec![Block::file(2, 1), Block::file(1, 3), Block::file(7, 3)];
        let new_index = set_to_space_and_merge(&mut blocks, 0, 1);
        assert_eq!(new_index, 0, "invalid new_index");
        assert_eq!(
            blocks,
            vec![Block::space(1), Block::file(1, 3), Block::file(7, 3),]
        );
    }

    #[test]
    fn test_set_to_space_and_merge_above() {
        let mut blocks = vec![Block::file(1, 3), Block::file(7, 3), Block::space(1)];
        let new_index = set_to_space_and_merge(&mut blocks, 1, 2);
        assert_eq!(new_index, 1, "invalid new_index");
        assert_eq!(blocks, vec![Block::file(1, 3), Block::space(3),]);
    }

    #[test]
    fn test_set_to_space_and_merge_below() {
        let mut blocks = vec![
            Block::file(1, 3),
            Block::space(2),
            Block::space(1),
            Block::file(7, 3),
        ];
        let new_index = set_to_space_and_merge(&mut blocks, 3, 2);
        assert_eq!(new_index, 1, "invalid new_index");
        assert_eq!(blocks, vec![Block::file(1, 3), Block::space(5),]);
    }

    #[test]
    fn test_blocks_to_string() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let mut map = parse_file_map(data.as_str()).unwrap();
        let actual = blocks_to_str(&mut map);
        assert_eq!(actual, "00...111...2...333.44.5555.6666.777.888899");
    }

    //=============================================================
    #[fixture]
    fn initial_map() -> Vec<Block> {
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
    }

    #[fixture]
    fn compact_map() -> Vec<Block> {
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
    }
    #[fixture]
    fn compact_map_without_fragments() -> Vec<Block> {
        vec![
            Block::file(0, 2),
            Block::file(9, 2),
            Block::file(2, 1),
            Block::file(1, 3),
            Block::file(7, 3),
            Block::space(1),
            Block::file(4, 2),
            Block::space(1),
            Block::file(3, 3),
            Block::space(4),
            Block::file(5, 4),
            Block::space(1),
            Block::file(6, 4),
            Block::space(5),
            Block::file(8, 4),
            Block::space(2),
        ]
    }
}
