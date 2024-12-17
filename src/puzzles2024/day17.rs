use anyhow::{anyhow, Result};
use itertools::Itertools;
use regex::Regex;

pub fn solve(data: &str) -> Result<String> {
    let (state, prog, _) = parse_data(data)?;
    let mut emulator = Emulator::new(state, &prog);
    emulator.run()?;
    let out = emulator.state.output.iter().join(",");
    Ok(out)
}

pub fn solve2(data: &str) -> Result<String> {
    let (_, _, prog_str) = parse_data(data)?;
    let input = parse_program_code(prog_str)?;
    println!("expected: {:o}", 117440);

    let inverse = InverseProblem::new(&input);
    if let Some(result) = inverse.find_input(0, 0) {
        Ok(result.to_string())
    } else {
        Err(anyhow!("no solution found"))
    }
}

//===================================================== definitions

/// Represents a computer emulator
///
/// It runs the program and manages the state
/// The `output_limit` allows early termination once a given length of
///output is reached.
struct Emulator<'a> {
    state: State,
    program: &'a Vec<Instruction>,
    output_limit: Option<usize>,
}

/// represents the state of the emulator
struct State {
    reg_a: u64,
    reg_b: u64,
    reg_c: u64,
    pc: usize,
    output: Vec<u64>,
}

/// Represents the instruction set
#[derive(Debug, PartialEq)]
enum Instruction {
    Adv(Combo),
    Bxl(u64),
    Bst(Combo),
    Jnz(usize),
    Bxc,
    Out(Combo),
    Bdv(Combo),
    Cdv(Combo),
}

/// represent the combo operands
#[derive(Debug, PartialEq)]
enum Combo {
    Value(u8),
    RegA,
    RegB,
    RegC,
}

/// Represent the inverse problem of finding the initial state, for part-2
struct InverseProblem<'a> {
    input: &'a Vec<u64>,
    prog: Vec<Instruction>,
}

//===================================================== implementation

impl<'a> Emulator<'a> {
    fn new(state: State, program: &'a Vec<Instruction>) -> Emulator<'a> {
        Emulator {
            state,
            program,
            output_limit: None,
        }
    }

    fn with_output_limit(mut self, limit: usize) -> Self {
        self.output_limit = Some(limit);
        self
    }

    fn run(&mut self) -> Result<()> {
        for _ in 0..1000 {
            if self.state.pc >= self.program.len() {
                return Ok(());
            }
            if let Some(limit) = self.output_limit {
                if self.state.output.len() >= limit {
                    return Ok(());
                }
            }
            self.state.execute(&self.program[self.state.pc])?;
        }
        Err(anyhow!(
            "too many steps: pc={}, len={}",
            self.state.pc,
            self.program.len()
        ))
    }
}
impl State {
    fn new(reg_a: u64, reg_b: u64, reg_c: u64) -> State {
        State {
            reg_a,
            reg_b,
            reg_c,
            pc: 0,
            output: vec![],
        }
    }

    fn execute(&mut self, instruction: &Instruction) -> Result<()> {
        // println!("[pc={}] execute {instruction:?}", self.pc);
        match instruction {
            Instruction::Adv(op) => {
                let value = op.evaluate(self);
                // println!("    {op:?} = {value}");
                self.reg_a >>= value;
            }
            Instruction::Bxl(value) => {
                self.reg_b ^= value;
            }
            Instruction::Bst(op) => {
                let value = op.evaluate(self);
                // println!("    {op:?} = {value}");
                self.reg_b = value % 8;
            }
            Instruction::Jnz(index) => {
                if self.reg_a > 0 {
                    self.pc = *index;
                    return Ok(()); // avoid auto pc increment
                }
            }
            Instruction::Bxc => {
                self.reg_b ^= self.reg_c;
            }
            Instruction::Out(op) => {
                let value = op.evaluate(self);
                // println!("    {op:?} = {value}");
                self.output.push(value % 8);
            }
            Instruction::Bdv(op) => {
                let value = op.evaluate(self);
                // println!("    {op:?} = {value}");
                self.reg_b = self.reg_a >> value;
            }
            Instruction::Cdv(op) => {
                let value = op.evaluate(self);
                // println!("    {op:?} = {value}");
                self.reg_c = self.reg_a >> value;
            }
        }
        self.pc += 1;
        Ok(())
    }
}

impl Instruction {
    fn parse(opcode: u8, operand: u64) -> Result<Instruction> {
        match opcode {
            0 => Ok(Instruction::Adv(Combo::from(u8::try_from(operand)?))),
            1 => Ok(Instruction::Bxl(operand.try_into()?)),
            2 => Ok(Instruction::Bst(Combo::from(u8::try_from(operand)?))),
            3 => Ok(Instruction::Jnz(operand.try_into()?)),
            4 => Ok(Instruction::Bxc),
            5 => Ok(Instruction::Out(Combo::from(u8::try_from(operand)?))),
            6 => Ok(Instruction::Bdv(Combo::from(u8::try_from(operand)?))),
            7 => Ok(Instruction::Cdv(Combo::from(u8::try_from(operand)?))),
            _ => Err(anyhow!("invalid opcode: {opcode}")),
        }
    }
}

impl Combo {
    fn evaluate(&self, state: &State) -> u64 {
        match self {
            Combo::Value(value) => *value as u64,
            Combo::RegA => state.reg_a,
            Combo::RegB => state.reg_b,
            Combo::RegC => state.reg_c,
        }
    }
}

impl From<u8> for Combo {
    fn from(operand: u8) -> Self {
        match operand {
            0..4 => Combo::Value(operand),
            4 => Combo::RegA,
            5 => Combo::RegB,
            6 => Combo::RegC,
            _ => unreachable!(), // todo: replace with a TryFrom and bubble up the error
        }
    }
}
fn parse_data(s: &str) -> Result<(State, Vec<Instruction>, String)> {
    let re = Regex::new(
        r"Register A: (?<A>\d+)\nRegister B: (?<B>\d+)\nRegister C: (?<C>\d+)\n\nProgram: (?<prog>(?:\d+,)*\d+)",
    )?;
    if let Some(captures) = re.captures(s) {
        let reg_a = captures["A"].parse::<u64>()?;
        let reg_b = captures["B"].parse::<u64>()?;
        let reg_c = captures["C"].parse::<u64>()?;
        let state = State::new(reg_a, reg_b, reg_c);
        let program_string = String::from(&captures["prog"]);
        let program = parse_instructions(&program_string)?;
        Ok((state, program, program_string))
    } else {
        Err(anyhow!("bad input format"))
    }
}

fn parse_instructions(s: &str) -> Result<Vec<Instruction>> {
    s.split(',')
        .tuples()
        .map(|(instruction, operand)| {
            let opcode = instruction.parse::<u8>()?;
            let operand = operand.parse::<u64>()?;
            Instruction::parse(opcode, operand)
        })
        .collect::<Result<Vec<_>>>()
}

fn parse_program_code(prog_str: String) -> Result<Vec<u64>> {
    let input = prog_str
        .split(',')
        .map(|i| {
            i.parse::<u64>()
                .or_else(|err| Err(anyhow!("invalid entry in instruction list: {err}")))
        })
        .collect::<Result<Vec<u64>>>()?;
    Ok(input)
}

// used for debug
#[allow(dead_code)]

fn print_prog(prog: &Vec<Instruction>) {
    for (i, instruction) in prog.iter().enumerate() {
        println!("{i:3}: {instruction:?}");
    }
}

impl<'a> InverseProblem<'a> {
    fn new(input: &'a Vec<u64>) -> InverseProblem<'a> {
        let out = input.iter().map(|c| c.to_string()).join(",");
        let prog = parse_instructions(&out).unwrap();
        InverseProblem { input, prog }
    }

    fn execute(&self, a: u64, length: usize) -> Vec<u64> {
        let state = State::new(a, 0, 0);
        let mut emulator = Emulator::new(state, &self.prog).with_output_limit(length);
        emulator.run().unwrap();
        emulator.state.output
    }

    fn is_input_good(&self, a: u64, length: usize) -> bool {
        let out = self.execute(a, length);
        let n = self.input.len();
        self.input[n - length..n] == out
    }

    fn find_input(&self, current: u64, length: usize) -> Option<u64> {
        let a_left_shifted = current << 3;
        for a_right_digit in 0..8 {
            let a = a_left_shifted + a_right_digit;
            if self.is_input_good(a, length) {
                if length == self.input.len() {
                    return Some(a);
                }
                if let Some(result) = self.find_input(a, length + 1) {
                    return Some(result);
                }
            }
        }
        None
    }
}

//===================================================== unit tests

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::fs;

    #[rstest]
    fn test_part1(data: String) {
        assert_eq!(solve(&data).unwrap(), "4,6,3,5,6,3,5,2,1,0");
    }

    #[rstest]
    // #[ignore]
    fn test_part2(data2: String) {
        assert_eq!(solve2(data2.as_str()).unwrap(), "117440");
    }

    #[rstest]
    fn test_part2_actual(actual_data: String) {
        assert_eq!(solve2(actual_data.as_str()).unwrap(), "37221334433268");
    }

    //============================================================= iternal

    #[rstest]
    #[case::adv(0, 4, Instruction::Adv(Combo::RegA))]
    #[case::bxl(2, 5, Instruction::Bst(Combo::RegB))]
    #[case::out(5, 6, Instruction::Out(Combo::RegC))]
    #[case::bdv(6, 0, Instruction::Bdv(Combo::Value(0)))]
    #[case::cdv(7, 1, Instruction::Cdv(Combo::Value(1)))]
    #[case::bxl(1, 1, Instruction::Bxl(1))]
    #[case::jnz(3, 123456, Instruction::Jnz(123456))]
    #[case::bxc(4, 123456, Instruction::Bxc)]
    fn test_instruction_parse(
        #[case] opcode: u8,
        #[case] operand: u64,
        #[case] expected: Instruction,
    ) {
        assert_eq!(Instruction::parse(opcode, operand).unwrap(), expected);
    }

    #[rstest]
    #[case::operand_too_large(0, 44567)]
    #[should_panic]
    fn test_instruction_parse_error(#[case] opcode: u8, #[case] operand: u64) {
        let _ = Instruction::parse(opcode, operand).unwrap();
    }

    #[rstest]
    fn test_parse_data(data: String) {
        let (state, prog, _) = parse_data(&data).unwrap();
        assert_eq!(state.reg_a, 729);
        assert_eq!(state.reg_b, 0);
        assert_eq!(state.reg_c, 0);
        assert_eq!(
            prog,
            vec![
                Instruction::Adv(Combo::Value(1)),
                Instruction::Out(Combo::RegA),
                Instruction::Jnz(0),
            ]
        );
    }

    #[test]
    fn test_run_prog_example_1() {
        let state = State::new(0, 0, 9);
        let prog = parse_instructions("2,6").unwrap();
        let mut emulator = Emulator::new(state, &prog);
        emulator.run().unwrap();
        assert_eq!(emulator.state.reg_b, 1);
    }

    #[test]
    fn test_run_prog_example_2() {
        let state = State::new(10, 0, 0);
        let prog = parse_instructions("5,0,5,1,5,4").unwrap();
        let mut emulator = Emulator::new(state, &prog);
        emulator.run().unwrap();
        assert_eq!(emulator.state.output, vec![0, 1, 2]);
    }

    #[test]
    fn test_run_prog_example_3() {
        let state = State::new(2024, 0, 0);
        let prog = parse_instructions("0,1,5,4,3,0").unwrap();
        let mut emulator = Emulator::new(state, &prog);
        emulator.run().unwrap();
        assert_eq!(emulator.state.output, vec![4, 2, 5, 6, 7, 7, 7, 7, 3, 1, 0]);
        assert_eq!(emulator.state.reg_a, 0);
    }

    #[test]
    fn test_run_prog_example_4() {
        let state = State::new(0, 29, 0);
        let prog = parse_instructions("1,7").unwrap();
        let mut emulator = Emulator::new(state, &prog);
        emulator.run().unwrap();
        assert_eq!(emulator.state.reg_b, 26);
    }
    #[test]
    fn test_run_prog_example_5() {
        let state = State::new(0, 2024, 43690);
        let prog = parse_instructions("4,0").unwrap();
        let mut emulator = Emulator::new(state, &prog);
        emulator.run().unwrap();
        assert_eq!(emulator.state.reg_b, 44354);
    }

    #[test]
    fn test_part2_example() {
        let input = [0, 3, 4, 5, 3, 0];
        let a: u64 = input.into_iter().fold(0, |acc, val| (acc << 3) + val) << 3;
        println!("a   ={a} -> {a:#18b}");
        let state = State::new(a, 0, 0);
        let prog = parse_instructions("0,3,5,4,3,0").unwrap();
        let mut emulator = Emulator::new(state, &prog);
        emulator.run().unwrap();
        assert_eq!(emulator.state.output, vec![0, 3, 5, 4, 3, 0]);
        assert_eq!(a, 117440)
    }

    #[test]
    fn test_part2_step1() {
        let input = vec![2, 4, 1, 2, 7, 5, 1, 3, 4, 3, 5, 5, 0, 3, 3, 0];
        let invert = InverseProblem::new(&input);

        let res = invert.find_input(0, 0);
        println!("res = {res:?}");

        let out = invert.execute(res.unwrap(), usize::MAX);
        assert_eq!(&out, &input);
    }

    //============================================================= fixtures

    #[fixture]
    fn data() -> String {
        fs::read_to_string("data/year_2024/day_17_test_input.txt").unwrap()
    }

    #[fixture]
    fn data2() -> String {
        fs::read_to_string("data/year_2024/day_17_test_input_2.txt").unwrap()
    }

    #[fixture]
    fn actual_data() -> String {
        fs::read_to_string("data/year_2024/day_17_input.txt").unwrap()
    }
}
