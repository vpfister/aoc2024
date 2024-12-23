use anyhow::{anyhow, Error, Result};
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Display, Formatter};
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
    let mut nodes = BTreeMap::<Node, BTreeSet<Node>>::new();
    for (left_node, right_edges) in &edges.iter().chunk_by(|edge| edge.0) {
        let right_nodes = right_edges.map(|edge| edge.1).collect::<BTreeSet<_>>();
        // println!("{left_node}: {:?}", &right_nodes);
        nodes.insert(left_node, right_nodes);
    }
    let mut result = Vec::<Vec<Node>>::new();
    for (left_node, right_nodes) in nodes.iter() {
        for i in 0..right_nodes.len() - 1 {
            let mut right_iter = right_nodes.iter().skip(i);
            let first = right_iter.next().unwrap();
            if let Some(neighbours_of_first) = nodes.get(first) {
                for right in right_iter.filter(|right| neighbours_of_first.contains(right)) {
                    result.push(Vec::from([
                        left_node.clone(),
                        first.clone(),
                        right.clone(),
                    ]));
                }
            }
        }
    }
    result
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
        let expected = parse_node_set(expected.as_str()).unwrap();
        let actual = find_subgraph_3(&edges);
        assert_eq!(actual, expected);
    }

    fn parse_node_set(s: &str) -> Result<Vec<Vec<Node>>> {
        s.lines()
            .map(|line| {
                line.split('-')
                    .map(|node| node.parse::<Node>())
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()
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
}
