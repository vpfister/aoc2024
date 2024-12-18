use anyhow::{anyhow, Error, Result};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::str::FromStr;

//===================================================== public

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    solve_for_step(data, 1024).and_then(|result| Ok(result.to_string()))
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    Ok("".to_string())
}

//===================================================== definitions

fn solve_for_step(data: &str, step: usize) -> Result<usize> {
    let memory = data.parse::<Memory>()?;
    let graph = memory.build_graph_at(step);
    graph
        .shortest_path(0, memory.size - 1)
        .ok_or(anyhow!("no result found"))
}

struct Memory {
    corrupted: Vec<usize>,
    x_max: usize,
    size: usize,
}

struct Graph {
    edges: BTreeMap<usize, BTreeSet<usize>>,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct NodeState {
    loc: usize,
    dist: usize,
}

//===================================================== implementations

impl Memory {
    fn build_graph_at(&self, num_steps: usize) -> Graph {
        let mut edges: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        let corrupted: BTreeSet<usize> =
            BTreeSet::from_iter(self.corrupted.iter().cloned().take(num_steps));
        for loc in 0..self.size {
            if corrupted.contains(&loc) {
                continue;
            }
            let neighbours = [-(self.x_max as i32), -1, 1, self.x_max as i32]
                .into_iter()
                .filter_map(|delta| self.neighbour_loc(loc, delta))
                .filter(|neighbour_loc| !corrupted.contains(neighbour_loc))
                .collect::<BTreeSet<_>>();
            edges.insert(loc, neighbours);
        }
        Graph { edges }
    }

    fn neighbour_loc(&self, loc: usize, delta: i32) -> Option<usize> {
        let new_loc = (loc as i32) + delta;
        if new_loc < 0 {
            return None;
        }
        let new_loc = new_loc as usize;
        if new_loc > self.size {
            return None;
        }
        let is_x_same = (loc % self.x_max) == (new_loc % self.x_max);
        let is_y_same = (loc / self.x_max) == (new_loc / self.x_max);
        if is_x_same ^ is_y_same {
            Some(new_loc)
        } else {
            None
        }
    }
}
impl FromStr for Memory {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut x_max = 0;
        let mut y_max = 0;
        let coords = s
            .lines()
            .map(|line| {
                let (x, y) = line
                    .split_once(',')
                    .ok_or(anyhow!("invalid data: '{line}'"))?;
                let x = x.parse::<usize>()?;
                let y = y.parse::<usize>()?;
                x_max = x_max.max(x);
                y_max = y_max.max(y);
                Ok((x, y))
            })
            .collect::<Result<Vec<_>>>()?;
        x_max += 1;
        y_max += 1;
        let corrupted = coords
            .into_iter()
            .map(|(x, y)| x + x_max * y)
            .collect::<Vec<_>>();
        Ok(Memory {
            corrupted,
            x_max,
            size: x_max * y_max,
        })
    }
}

impl Graph {
    fn shortest_path(self, start: usize, end: usize) -> Option<usize> {
        let mut heap = BinaryHeap::<NodeState>::new();
        let mut dist = BTreeMap::<usize, usize>::new();
        heap.push(NodeState::new(start, 0));
        while let Some(node) = heap.pop() {
            if node.loc == end {
                return Some(node.dist);
            }
            dist.entry(node.loc)
                .and_modify(|d| {
                    if node.dist < *d {
                        for new_loc in self.edges.get(&node.loc).unwrap() {
                            heap.push(NodeState::new(*new_loc, node.dist + 1));
                        }
                        *d = node.dist;
                    }
                })
                .or_insert_with(|| {
                    if let Some(edges) = self.edges.get(&node.loc) {
                        for new_loc in edges {
                            heap.push(NodeState::new(*new_loc, node.dist + 1));
                        }
                    }
                    node.dist
                });
        }
        None
    }
}

impl NodeState {
    fn new(loc: usize, dist: usize) -> Self {
        NodeState { loc, dist }
    }
}
/// implement a reverse ordering for NodePath, to turn the max-heap into a min-heap
impl Ord for NodeState {
    fn cmp(&self, other: &Self) -> Ordering {
        // note the inversion other <-> self here !!!
        other
            .dist
            .cmp(&self.dist)
            .then_with(|| self.loc.cmp(&other.loc))
    }
}

impl PartialOrd for NodeState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}


//===================================================== tests

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve_for_step(&data, 12).unwrap(), 22);
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "");
    }

    //============================================================= iternal

    #[rstest]
    fn test_parse(memory: Memory) {
        assert_eq!(memory.size, 49);
        assert_eq!(memory.x_max, 7);
        let actual = memory.corrupted.into_iter().take(3).collect::<Vec<_>>();
        let expected = vec![33, 18, 39];
        assert_eq!(actual, expected);
    }

    #[rstest]
    fn test_build_graph_at(graph: Graph) {
        assert_eq!(graph.edges.len(), 49 - 12);
        let actual = graph
            .edges
            .get(&10)
            .unwrap()
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        let expected = vec![11, 17];
        assert_eq!(actual, expected);
    }

    #[rstest]
    fn test_shortest_path(graph: Graph) {
        let actual = graph.shortest_path(0, 48).unwrap();
        assert_eq!(actual, 22);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_18_test_input.txt").unwrap()
    }

    #[fixture]
    fn memory(data: String) -> Memory {
        data.parse::<Memory>().unwrap()
    }

    #[fixture]
    fn graph(memory: Memory) -> Graph {
        memory.build_graph_at(12)
    }
}
