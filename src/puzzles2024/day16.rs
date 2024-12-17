use anyhow::Result;
use itertools::Itertools;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let grid = Grid::parse(&data);
    let graph = grid.build_graph();
    let start = graph.get_node(grid.start, Direction::E).unwrap();
    let end = graph.get_node(grid.end, Direction::E).unwrap();
    let length = graph.find_shortest_path_length(&start, &end).unwrap();
    Ok(length as i64)
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    let grid = Grid::parse(&data);
    let graph = grid.build_graph();
    let start = graph.get_node(grid.start, Direction::E).unwrap();
    let end = graph.get_node(grid.end, Direction::E).unwrap();
    let locations = graph.get_shortest_path_locations(&start, &end).unwrap();
    Ok(locations.len() as i64)
}

//=====================================================

struct Grid {
    cols: usize,
    size: usize,
    walls: BTreeSet<usize>,
    start: usize,
    end: usize,
}

struct Graph {
    nodes: BTreeMap<NodeKey, Node>,
    distances: BTreeSet<NodeDistance>,
}

#[derive(PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Debug)]
struct NodeKey {
    loc: usize,
    dir: Direction,
}

#[derive(PartialEq, Eq)]
struct Node {
    key: NodeKey,
    distance: u32,
    neighbours: BTreeMap<NodeKey, u32>,
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct NodeDistance {
    key: NodeKey,
    distance: u32,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, PartialOrd, Ord)]
enum Direction {
    N,
    S,
    E,
    W,
}

#[derive(Debug)]
struct Path {
    distance: u32,
    previous_nodes: BTreeSet<NodeKey>,
}

struct ReversePath<'a> {
    locations: BTreeSet<usize>,
    paths: &'a BTreeMap::<NodeKey, Path>
}


// ========================================
//   implementations
// ========================================

impl Grid {
    fn parse(s: &str) -> Grid {
        let mut lines = s.lines().map(|line| line.trim());
        let cols = lines.clone().map(|line| line.len()).next().unwrap();
        let data = lines.join("");
        let walls = BTreeSet::from_iter(data.char_indices().filter_map(|(loc, c)| match c {
            '#' => Some(loc),
            _ => None,
        }));
        let size = walls.last().unwrap() + 1;
        let start = data.find('S').unwrap();
        let end = data.find('E').unwrap();
        Grid {
            cols,
            size,
            walls,
            start,
            end,
        }
    }

    fn build_graph(&self) -> Graph {
        let mut graph = Graph::new();
        (0..self.size)
            .filter(|loc| !self.walls.contains(loc))
            .cartesian_product(Direction::all())
            .for_each(|(loc, dir)| {
                let node = graph.add_node(loc, dir);

                Direction::all()
                    .into_iter()
                    .filter(|d| d != &dir)
                    .for_each(|d| {
                        node.add_neighbour(NodeKey::new(loc, d), ROTATION_COST);
                    });
                if let Some(neighbour_loc) = self.moved_loc(loc, dir) {
                    node.add_neighbour(NodeKey::new(neighbour_loc, dir), MOVEMENT_COST);
                }
            });

        graph
    }

    fn moved_loc(&self, loc: usize, dir: Direction) -> Option<usize> {
        match dir {
            Direction::N => self.move_loc_row(loc, -1),
            Direction::S => self.move_loc_row(loc, 1),
            Direction::E => self.move_loc_col(loc, 1),
            Direction::W => self.move_loc_col(loc, -1),
        }
            .and_then(|new_loc| {
                if self.walls.contains(&new_loc) {
                    None
                } else {
                    Some(new_loc)
                }
            })
    }

    fn move_loc_row(&self, loc: usize, delta: i32) -> Option<usize> {
        let new_loc = (loc as i32) + delta * (self.cols as i32);
        if new_loc >= 0 {
            let new_loc = new_loc as usize;
            if new_loc < self.size {
                return Some(new_loc);
            }
        }
        None
    }

    fn move_loc_col(&self, loc: usize, delta: i32) -> Option<usize> {
        let new_loc = (loc as i32) + delta;
        if new_loc >= 0 {
            let new_loc = new_loc as usize;
            if (new_loc / self.cols) == (loc / self.cols) {
                return Some(new_loc);
            }
        }
        None
    }
}

impl Graph {
    fn new() -> Graph {
        Graph {
            nodes: Default::default(),
            distances: Default::default(),
        }
    }

    fn add_node(&mut self, loc: usize, dir: Direction) -> &mut Node {
        let key = NodeKey::new(loc, dir);
        let node = Node {
            key: key.clone(),
            distance: u32::MAX,
            neighbours: Default::default(),
        };
        let distance = NodeDistance {
            key: key.clone(),
            distance: node.distance,
        };
        self.distances.insert(distance);
        self.nodes.entry(key).or_insert(node)
    }

    fn get_node(&self, loc: usize, dir: Direction) -> Option<&Node> {
        self.nodes.get(&NodeKey::new(loc, dir))
    }

    fn find_shortest_path_length(&self, start: &Node, end: &Node) -> Option<u32> {
        self.find_shortest_path(start, end).and_then(|(_, length)| Some(length))
    }

    fn get_shortest_path_locations(&self, start: &Node, end: &Node) -> Option<BTreeSet<usize>> {
        let (paths, _) = self.find_shortest_path(start, end).unwrap();
        let mut rev = ReversePath::new(&paths);
        rev.collect_locations(&end.key);
        Some(rev.locations)
    }

    /// find the shortest weighted path using dijkstra algorithm
    fn find_shortest_path(&self, start: &Node, end: &Node) -> Option<(BTreeMap<NodeKey, Path>, u32)> {
        let mut distances = BTreeMap::<NodeKey, Path>::new();
        let mut heap = BinaryHeap::<NodeDistance>::new();
        distances.insert(start.key.clone(), Path::new(0));
        heap.push(NodeDistance::new(&start.key, 0));

        while let Some(NodeDistance { key, distance }) = heap.pop() {
            if key.loc == end.key.loc {
                assert!(distances.contains_key(&key));
                return Some((distances, distance));
            }
            if distance > distances.get(&key).unwrap().distance {
                continue;
            }
            let current = self.nodes.get(&key).unwrap();
            for (neighbour_key, cost) in &current.neighbours {
                let new_node = NodeDistance::new(neighbour_key, distance + cost);

                let k = neighbour_key.clone();
                distances
                    .entry(k)
                    .and_modify(|path| {
                        if new_node.distance < path.distance {
                            path.set_to(new_node.distance, key);
                            heap.push(new_node);
                        } else if new_node.distance == path.distance {
                            path.add_previous(key);
                            heap.push(new_node);
                        }
                    })
                    .or_insert_with(|| {
                        heap.push(new_node);
                        Path::new_with_previous(new_node.distance, key)
                    });
            }
        }
        None
    }
}

impl Node {
    fn add_neighbour(&mut self, key: NodeKey, weight: u32) {
        self.neighbours.insert(key, weight);
    }
}

impl NodeKey {
    fn new(loc: usize, dir: Direction) -> NodeKey {
        NodeKey { loc, dir }
    }
}

impl NodeDistance {
    fn new(key: &NodeKey, distance: u32) -> NodeDistance {
        NodeDistance {
            key: key.clone(),
            distance,
        }
    }
}

/// implementing Ord in "reverse" is needed to use the min-heap as a "max"-heap
impl Ord for NodeDistance {
    fn cmp(&self, other: &Self) -> Ordering {
        other.distance.cmp(&self.distance)
            .then_with(|| self.key.loc.cmp(&other.key.loc))
            .then_with(|| self.key.dir.cmp(&other.key.dir))
    }
}

impl PartialOrd for NodeDistance {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Direction {
    fn all() -> Vec<Direction> {
        vec![Direction::N, Direction::S, Direction::E, Direction::W]
    }
}

impl Path {
    fn new(distance: u32) -> Path {
        Path {
            distance,
            previous_nodes: Default::default(),
        }
    }

    fn new_with_previous(distance: u32, previous: NodeKey) -> Path {
        Path {
            distance,
            previous_nodes: BTreeSet::from([previous]),
        }
    }

    fn add_previous(&mut self, key: NodeKey) -> bool{
        self.previous_nodes.insert(key)
    }

    fn set_to(&mut self, distance: u32, previous: NodeKey) {
        self.distance = distance;
        self.previous_nodes.clear();
        self.previous_nodes.insert(previous);
    }
}

impl Default for Path {
    fn default() -> Self {
        Path::new(u32::MAX)
    }
}

impl<'a> ReversePath<'a> {
    fn new(paths: &'a BTreeMap::<NodeKey, Path>) -> ReversePath<'a> {
        ReversePath {
            locations: Default::default(),
            paths
        }
    }

    fn collect_locations(&mut self, key: &NodeKey) {
        let end_keys = BTreeSet::from_iter(
          self.paths.keys().filter(|k| k.loc == key.loc).cloned()
        );
        self._recurse_locations(&end_keys);
    }

    fn _recurse_locations(&mut self, keys: &BTreeSet<NodeKey>) {
        for key in keys {
            if let Some(path) = self.paths.get(&key) {
                self.locations.insert(key.loc);
                self._recurse_locations(&path.previous_nodes);
            }
        }
    }

}

const ROTATION_COST: u32 = 1000;
const MOVEMENT_COST: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1_1(data1: String) {
        assert_eq!(solve(&data1).unwrap(), 7036);
    }

    #[rstest]
    fn test_part1_2(data2: String) {
        assert_eq!(solve(&data2).unwrap(), 11048);
    }

    #[rstest]
    fn test_part2_1(data1: String) {
        assert_eq!(solve2(data1.as_str()).unwrap(), 45);
    }

    #[rstest]
    fn test_part2_2(data2: String) {
        assert_eq!(solve2(data2.as_str()).unwrap(), 64);
    }

    //============================================================= iternal

    #[rstest]
    fn test_parse(data1: String) {
        let grid = Grid::parse(&data1);
        let expected: Vec<usize> = vec![0, 1, 2, 15, 29, 51, 53];
        assert_eq!(grid.cols, 15);
        assert!(grid
            .walls
            .is_superset(&BTreeSet::from_iter(expected.into_iter())));
    }

    #[rstest]
    fn test_into_graph(data1: String) {
        let grid = Grid::parse(&data1);
        let graph = grid.build_graph();
        assert_eq!(graph.nodes.len(), 416);
        let start = graph.get_node(grid.start, Direction::E).unwrap();
        assert!(!grid.walls.contains(&(start.key.loc + 1)));
        assert_eq!(start.neighbours.len(), 4);
    }

    //============================================================= fixtures

    #[fixture]
    fn data1() -> String {
        fs::read_to_string("data/year_2024/day_16_test_input_1.txt").unwrap()
    }

    #[fixture]
    fn data2() -> String {
        fs::read_to_string("data/year_2024/day_16_test_input_2.txt").unwrap()
    }
}
