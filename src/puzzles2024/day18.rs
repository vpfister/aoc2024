use anyhow::{anyhow, Error, Result};
use itertools::Itertools;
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
    let memory = data.parse::<Memory>()?;
    memory
        .find_blocking_corruption()
        .ok_or(anyhow!("no result found"))
        .and_then(|(x, y)| Ok(format!("{x},{y}")))
}

//===================================================== definitions

fn solve_for_step(data: &str, step: usize) -> Result<usize> {
    let memory = data.parse::<Memory>()?;
    let graph = memory.build_graph_at(step);
    graph
        .shortest_path(0, memory.size - 1)
        .ok_or(anyhow!("no result found"))
        .and_then(|path| Ok(path.distance))
}

struct Memory {
    corrupted: Vec<usize>,
    x_max: usize,
    size: usize,
}

struct Graph {
    edges: BTreeMap<usize, BTreeSet<usize>>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
struct Path {
    locations: Vec<usize>,
    distance: usize,
}

//===================================================== implementations

impl Memory {
    fn build_graph_at(&self, num_steps: usize) -> Graph {
        let corrupted = self.corrupted_at(num_steps);
        self.build_graph(&corrupted)
    }

    fn corrupted_at(&self, num_steps: usize) -> BTreeSet<usize> {
        let corrupted: BTreeSet<usize> =
            BTreeSet::from_iter(self.corrupted.iter().cloned().take(num_steps));
        corrupted
    }

    fn build_graph(&self, corrupted: &BTreeSet<usize>) -> Graph {
        let mut edges: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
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

    fn find_blocking_corruption(&self) -> Option<(usize, usize)> {
        let mut corrupted = BTreeSet::<usize>::new();
        let mut locs_in_previous_path = BTreeSet::<usize>::from([self.corrupted[0]]);

        // add memory corruptions
        for loc in &self.corrupted {
            corrupted.insert(*loc);
            if !locs_in_previous_path.contains(&loc) {
                // locs not in the previous path cannot be blocking, skip them
                continue;
            }
            // find the shortest path
            let graph = self.build_graph(&corrupted);
            if let Some(path) = graph.shortest_path(0, self.size - 1) {
                locs_in_previous_path = BTreeSet::from_iter((&path.locations).iter().cloned());
            } else {
                // if none was found, we have the blocking point: return it
                let x = loc % self.x_max;
                let y = loc / self.x_max;
                return Some((x, y));
            }
        }
        None
    }

    #[allow(dead_code)]
    fn to_string_at(&self, num_steps: usize) -> String {
        let corrupted = self.corrupted_at(num_steps);
        self.to_string_for(&corrupted)
    }

    fn to_string_for(&self, corrupted: &BTreeSet<usize>) -> String {
        (0..self.size)
            .map(|i| if corrupted.contains(&i) { '#' } else { '.' })
            .chunks(self.x_max)
            .into_iter()
            .map(|mut chars| chars.join(""))
            .join("\n")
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
    fn shortest_path(self, start: usize, end: usize) -> Option<Path> {
        let mut heap = BinaryHeap::<Path>::new();
        let mut dist = BTreeMap::<usize, usize>::new();
        heap.push(Path::new(start));
        while let Some(node) = heap.pop() {
            if node.loc() == end {
                return Some(node);
            }
            dist.entry(node.loc())
                .and_modify(|d| {
                    if node.distance < *d {
                        for new_loc in self.edges.get(&node.loc()).unwrap() {
                            let new_node = node.with_new(*new_loc, 1);
                            heap.push(new_node);
                        }
                        *d = node.distance;
                    }
                })
                .or_insert_with(|| {
                    if let Some(edges) = self.edges.get(&node.loc()) {
                        for new_loc in edges {
                            let new_node = node.with_new(*new_loc, 1);
                            heap.push(new_node);
                        }
                    }
                    node.distance
                });
        }
        None
    }
}

impl Path {
    fn new(loc: usize) -> Self {
        Path {
            locations: vec![loc],
            distance: 0,
        }
    }

    fn with_new(&self, new_loc: usize, dist_to_new: usize) -> Self {
        let mut locations = self.locations.clone();
        locations.push(new_loc);
        Path {
            locations,
            distance: self.distance + dist_to_new,
        }
    }

    fn loc(&self) -> usize {
        self.locations[self.locations.len() - 1]
    }
}
/// implement a reverse ordering for NodePath, to turn the max-heap into a min-heap
impl Ord for Path {
    fn cmp(&self, other: &Self) -> Ordering {
        // note the inversion other <-> self here !!!
        other
            .distance
            .cmp(&self.distance)
            .then_with(|| self.loc().cmp(&other.loc()))
    }
}

impl PartialOrd for Path {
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
        assert_eq!(solve2(data.as_str()).unwrap(), "6,1");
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
        let path = graph.shortest_path(0, 48).unwrap();
        assert_eq!(path.locations.len() - 1, 22);
        assert_eq!(path.distance, 22);
    }

    #[rstest]
    fn test_blocking_corruption(memory: Memory) {
        let actual = memory.find_blocking_corruption().unwrap();
        assert_eq!(actual, (6, 1));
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
