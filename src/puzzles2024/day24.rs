use anyhow::{anyhow, Error, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;
use itertools::repeat_n;
use log::Level::Debug;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<String> {
    let result = 0;
    Ok(format!("{result}"))
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<String> {
    let result = 0;
    Ok(format!("{result}"))
}

//=====================================================

#[derive(PartialEq, Debug, Copy, Clone)]
/// operation executed by a gate
enum Op {
    And,
    Or,
    Xor,
}

#[derive(Copy, Clone, PartialEq, Debug, Ord, PartialOrd, Eq)]
/// Value of a wire
struct Wire(usize);

/// concrete gate
struct Gate {
    a: Wire,
    b: Wire,
    op: Op,
}

/// "compiled" device, which can be executed
struct Device {
    /// index of the gates by their output wire
    gates: BTreeMap<Wire, Gate>,

    /// names of each wire
    wires: Vec<WireDef>,

    /// index of wire (inverse of wires)
    wire_index: BTreeMap<WireDef, Wire>,

    /// dependency map for the wires
    children: BTreeMap<Wire, BTreeSet<Wire>>,

    /// execution order of the wires
    order: Vec<usize>,

    /// inputs for the device
    inputs: BTreeMap<Wire, u8>,
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Clone, Debug)]
/// Symbolic definition of a wire (by name)
struct WireDef(String);

/// Symbolic definition of a gate
struct GateDef {
    a: WireDef,
    b: WireDef,
    out: WireDef,
    op: Op,
}

/// Symbolic device definition
struct DeviceDef {
    gates: Vec<GateDef>,
    inputs: BTreeMap<WireDef, u8>,
}

// ====================================================================== implementation

impl DeviceDef {
    fn compile(self) -> Device {
        let mut wire_rank = self
            .inputs
            .keys()
            .map(|wd| (wd.clone(), 0))
            .collect::<BTreeMap<WireDef, usize>>();

        let mut wire_index = BTreeMap::<WireDef, Wire>::new();
        let mut wires = Vec::<WireDef>::new();

        let mut device = Device {
            gates: Default::default(),
            wires: Default::default(),
            wire_index: Default::default(),
            inputs: Default::default(),
            children: Default::default(),
            order: Default::default(),
        };

        for (wd, value) in self.inputs.iter() {
            device.add_wire(wd);
        }
        // let mut children = BTreeMap::<Wire, BTreeSet<Wire>>::new();
        for gd in self.gates.iter() {
            let wa = device.add_wire(&gd.a).clone();
            let wb = device.add_wire(&gd.b).clone();
            let wout = device.add_wire(&gd.out).clone();
            let gate = Gate {
                a: wa,
                b: wb,
                op: gd.op.clone(),
            };
            device.gates.insert(wout, gate);
            device.children
                .entry(wa.clone())
                .and_modify(|children| {
                    children.insert(wout);
                })
                .or_insert_with(|| BTreeSet::from([wout]));
        }
        let mut ranks = repeat_n(0, device.wires.len()).collect::<Vec<usize>>();
        for (wd, value) in self.inputs.iter() {
            let w = device.wire_index.get(wd).unwrap().clone();
            device.inputs.insert(w.clone(), *value);
            device.set_rank(w, 1, &mut ranks);
        }
        let mut order = (0..ranks.len()).collect::<Vec<usize>>();
        order.sort_by_key(|&i| &ranks[i]);
        device.order = order;
        device
    }
}

impl Device {
    fn add_wire(&mut self, wire_def: &WireDef) -> &Wire {
        self.wire_index.entry(wire_def.clone()).or_insert_with(|| {
            let i = self.wires.len();
            let wire = Wire(i);
            self.wires.push(wire_def.clone());
            wire
        })
    }

    fn set_rank(&self, wire: Wire, rank: usize, ranks: &mut Vec<usize>) {
        if ranks[wire.0] < rank {
            ranks[wire.0] = rank;
            if let Some(children) = self.children.get(&wire) {
                for child in children {
                    self.set_rank(child.clone(), rank + 1, ranks);
                }
            }
        }
    }
}
// ================
//    parsing
// ================

impl FromStr for DeviceDef {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (inputs, gates) = s.split_once("\n\n").ok_or(anyhow!("missing blank line"))?;
        let inputs = inputs
            .lines()
            .map(|line| {
                let (w, i) = line
                    .split_once(":")
                    .ok_or(anyhow!("invalid input: {line}"))?;
                Ok((WireDef(w.trim().to_string()), i.trim().parse::<u8>()?))
            })
            .collect::<Result<BTreeMap<WireDef, u8>>>()?;
        let gates = gates
            .lines()
            .map(|line| line.parse::<GateDef>())
            .collect::<Result<Vec<GateDef>>>()?;
        Ok(DeviceDef { inputs, gates })
    }
}

impl FromStr for GateDef {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (lhs, rhs) = s
            .split_once(" -> ")
            .ok_or(anyhow!("invalid gate definition: missing arrow in '{s}'"))?;
        let parts = lhs.split(" ").collect::<Vec<_>>();
        if parts.len() != 3 {
            return Err(anyhow!(
                "invalid Gate Definition: LHS should have 3 terms, got '{s}'"
            ));
        }
        Ok(GateDef {
            a: parts[0].parse::<WireDef>()?,
            b: parts[2].parse::<WireDef>()?,
            out: rhs.parse::<WireDef>()?,
            op: parts[1].parse::<Op>()?,
        })
    }
}

impl FromStr for WireDef {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(WireDef(s.trim().to_string()))
    }
}

impl<'a> From<&'a str> for WireDef {
    fn from(value: &'a str) -> Self {
        WireDef(value.to_string())
    }
}

impl FromStr for Op {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "OR" => Ok(Op::Or),
            "AND" => Ok(Op::And),
            "XOR" => Ok(Op::Xor),
            _ => Err(anyhow!("invalid op: '{}'", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    #[ignore]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "2024");
    }

    #[rstest]
    #[ignore]
    fn test_part2(data: String) {
        assert_eq!(solve2(data.as_str()).unwrap(), "0");
    }

    //============================================================= iternal

    #[rstest]
    fn test_from_str(data_a: String) {
        let device = DeviceDef::from_str(&data_a).unwrap();
        assert_eq!(
            device.inputs.keys().cloned().collect::<Vec<_>>(),
            make_wire_defs("x00,x01,x02,y00,y01,y02")
        );
        assert_eq!(device.gates.len(), 3);
        assert_eq!(device.gates[0].a, WireDef::from("x00"));
        assert_eq!(device.gates[1].b, WireDef::from("y01"));
        assert_eq!(device.gates[2].out, WireDef::from("z02"));
        assert_eq!(device.gates[1].op, Op::Xor);
    }

    #[rstest]
    fn test_compile(data_a: String) {
        let device = DeviceDef::from_str(&data_a).unwrap().compile();
        let expected = make_wire_defs("x00,x01,x02,y00,y01,y02,z00,z01,z02");
        assert_eq!(device.wires, expected);
        assert_eq!(device.gates.len(), 3);
        assert_eq!(device.order, vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
    }

    //============================================================= fixtures & helpers

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_24_test_input.txt").unwrap()
    }

    #[fixture]
    fn data_a() -> String {
        fs::read_to_string("data/year_2024/day_24_test_input_a.txt").unwrap()
    }

    fn make_wire_defs(s: &str) -> Vec<WireDef> {
        s.split(',')
            .map(|x| WireDef(x.to_string()))
            .collect::<Vec<_>>()
    }
}
