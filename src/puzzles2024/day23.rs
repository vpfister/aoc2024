use anyhow::{anyhow, Error, Result};
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Display, Formatter};
use std::iter::once;
use std::str::FromStr;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    let edges = read_data(&data).unwrap();
    let sub_graphs = find_subgraph_3(&edges);
    let result = sub_graphs
        .iter()
        .filter(|nodes| nodes.iter().any(|node| node.0 == 't'))
        .count();
    Ok(format!("{result}"))
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    let result: u64 = 0;
    Ok(format!("{result}"))
}

//=====================================================

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Node(char, char);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Edge(Node, Node);

impl FromStr for Node {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let chars = s.chars().collect::<Vec<_>>();
        match chars.len() {
            2 => Ok(Node(chars[0], chars[1])),
            _ => Err(anyhow!("invalid node: {s}")),
        }
    }
}

impl Display for Node {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.0, self.1)
    }
}

impl Debug for Node {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl FromStr for Edge {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (a, b) = s
            .split_once('-')
            .ok_or(anyhow!("invalid edge syntax: '{s}'"))?;
        if a < b {
            Ok(Edge(a.parse::<Node>()?, b.parse::<Node>()?))
        } else if b < a {
            Ok(Edge(b.parse::<Node>()?, a.parse::<Node>()?))
        } else {
            Err(anyhow!("invalid edge: '{s}' (self-referencing)"))
        }
    }
}

impl Display for Edge {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.0, self.1)
    }
}

impl Debug for Edge {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

fn read_data(s: &str) -> Result<Vec<Edge>> {
    s.lines()
        .map(|line| line.parse::<Edge>())
        .collect::<Result<Vec<_>>>()
        .and_then(|edges| Ok(edges.into_iter().sorted().collect::<Vec<_>>()))
}

fn find_subgraph_3(edges: &Vec<Edge>) -> Vec<Vec<Node>> {
    let mut nodes = build_graph(edges);
    let mut result = Vec::<Vec<Node>>::new();

    for (left_node, right_nodes) in nodes.iter() {
        for i in 0..right_nodes.len() - 1 {
            let mut right_iter = right_nodes.iter().skip(i);
            let first = right_iter.next().unwrap();

            if let Some(neighbours_of_first) = nodes.get(first) {
                for right in right_iter.filter(|right| neighbours_of_first.contains(right)) {
                    result.push(Vec::from([left_node.clone(), first.clone(), right.clone()]));
                }
            }
        }
    }
    result
}

fn build_graph(edges: &Vec<Edge>) -> BTreeMap<Node, BTreeSet<Node>> {
    let mut nodes = BTreeMap::<Node, BTreeSet<Node>>::new();
    for (left_node, right_edges) in &edges.iter().chunk_by(|edge| edge.0) {
        let right_nodes = right_edges.map(|edge| edge.1).collect::<BTreeSet<_>>();
        nodes.insert(left_node, right_nodes);
    }
    nodes
}

struct Graph {
    nodes: BTreeMap<Node, BTreeSet<Node>>,
}

impl Graph {
    fn from_edges(edges: &Vec<Edge>) -> Graph {
        Graph {
            nodes: build_graph(edges)
        }
    }

    fn max_subgraph(&self) -> BTreeSet<Node> {
        let mut out = Vec::<BTreeSet<Node>>::new();
        let r = BTreeSet::<Node>::new();
        let p = BTreeSet::<Node>::from_iter(self.nodes.keys().cloned());
        let x = BTreeSet::<Node>::new();

        self.bk2(r, p, x, &mut out);

        out.into_iter().max_by(|a, b| a.len().cmp(&b.len())).unwrap()
    }

    fn bk2(&self, r: BTreeSet<Node>, p: BTreeSet<Node>, x: BTreeSet<Node>, out: &mut Vec<BTreeSet<Node>>) {
        if p.is_empty() && x.is_empty() {
            out.push(r.clone());
        }
    }

}


fn find_largest_subgraph(edges: &Vec<Edge>) -> BTreeSet<Node> {
    let mut nodes = build_graph(edges);
    println!("nodes:\n{:?}\n", &nodes);

    let mut results = Vec::<BTreeSet<Node>>::new();
    let mut max_count: usize = 0;
    for (left, rights) in nodes.iter() {
        println!("nodes[{left}] = {rights:?} ");
        // let mut buf = rights.iter().cloned().collect::<BTreeSet<_>>();
        let mut buf = BTreeSet::<Node>::from([left.clone()]);
        for right in rights.iter().rev() {
            println!("  - buf = {buf:?} ");
            if let Some(right_neighbours) = nodes.get(right) {
                println!("    nodes[{right}] -> {right_neighbours:?}");
                if right_neighbours.is_superset(rights) {
                    // buf.retain(|node| right_neighbours.contains(node) || );
                    buf.insert(right.clone());
                    println!("    subset => buf -> {buf:?}");
                }
            } else {
                buf.insert(right.clone());
                println!("    '{right}' not in nodes, buf -> {buf:?}");
            }
        }
        buf.insert(left.clone());
        max_count = max_count.max(buf.len());
        results.push(buf);
    }
    results = results.into_iter().filter(|r| r.len() == max_count).collect::<Vec<_>>();
    println!("results:\n{:?}\n", results);

    results.pop().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "7");
    }

    #[rstest]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "0");
    }

    //============================================================= iternal

    #[test]
    fn test_node_display() {
        assert_eq!(format!("{}", Node('a', 'b')), "ab");
    }

    #[test]
    fn test_edge_display() {
        assert_eq!(format!("{}", Edge(Node('a', 'b'), Node('c', 'd'))), "ab-cd");
    }

    #[rstest]
    fn test_read_data(data: String) {
        let actual = read_data(&data).unwrap();
        assert_eq!(actual.len(), 32);
        assert_eq!(actual[0], Edge(Node('a', 'q'), Node('c', 'g')));
        assert_eq!(actual[31], Edge(Node('w', 'h'), Node('y', 'n')));
    }

    #[rstest]
    fn test_read_data_is_sorted(edges: Vec<Edge>) {
        assert!(edges.is_sorted());
    }

    #[rstest]
    #[case::single_3("ab-cd\nab-ef\ncd-ef", "ab-cd-ef")]
    #[case::single_3_plus_one("ab-cd\nab-ef\ncd-ef\nab-xy", "ab-cd-ef")]
    #[case::single_3_plus_two("ab-cd\nab-ef\ncd-ef\nab-xy\nab-yz", "ab-cd-ef")]
    #[case::double_3("ab-cd\nab-ef\ncd-ef\nab-xy\nab-yz\nxy-yz", "ab-cd-ef\nab-xy-yz")]
    fn test_find_subgraph_3(#[case] data: String, #[case] expected: String) {
        let edges = read_data(&data).unwrap();
        let expected = parse_node_sets(expected.as_str()).unwrap();
        let actual = find_subgraph_3(&edges);
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::single_3("ab-cd\nab-ef\ncd-ef", "ab-cd-ef")]
    #[case::single_3("kh-tc\nka-co\ntb-ka\nwh-tc\nta-co\nde-co\ntc-td\nta-ka\nde-ta\nkh-ta\nco-tc\n", "co-de-ka-ta")]
    fn test_find_largest_subgraph(#[case] data: String, #[case] expected: String) {
        let edges = read_data(&data).unwrap();
        let expected = parse_node_set(expected.as_str()).unwrap();
        let actual = find_largest_subgraph(&edges);
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[ignore]
    fn test_find_largest_subgraph_data(data: String) {
        let expected = "co-de-ka-ta";
        let edges = read_data(&data).unwrap();
        let expected = parse_node_set(expected).unwrap();
        let actual = find_largest_subgraph(&edges);
        assert_eq!(actual, expected);
    }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_23_test_input.txt").unwrap()
    }

    #[fixture]
    fn edges(data: String) -> Vec<Edge> {
        read_data(&data).unwrap()
    }

    fn parse_node_sets(s: &str) -> Result<Vec<Vec<Node>>> {
        s.lines()
            .map(|line| {
                line.split('-')
                    .map(|node| node.parse::<Node>())
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()
    }

    fn parse_node_set(s: &str) -> Result<BTreeSet<Node>> {
        s.split('-')
            .map(|node| node.parse::<Node>())
            .collect::<Result<BTreeSet<_>>>()
    }
}
