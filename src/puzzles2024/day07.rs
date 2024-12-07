use anyhow::{anyhow, Result};
use itertools::Itertools;

#[allow(unused_variables)]
pub fn solve(data: &str) -> Result<i64> {
    let result = data
        .lines()
        .filter_map(|line| {
            let (test_value, operands) = parse_line(line).unwrap();
            match is_equation_possible(test_value, &operands) {
                true => Some(test_value),
                false => None,
            }
        })
        .sum::<u64>();

    Ok(i64::try_from(result)?)
}

fn parse_line(line: &str) -> Result<(u64, Vec<u64>)> {
    let (test_value, operands) = line.split_once(':').unwrap();
    let test_value = test_value
        .parse::<u64>()
        .or_else(|err| Err(anyhow!("failed to parse test value: {test_value} ({err})")))?;
    let operands = operands
        .trim()
        .split(' ')
        .map(|value| {
            value
                .parse::<u64>()
                .or_else(|err| Err(anyhow!("failed to parse operand: '{value}' ({err})")))
        })
        .collect::<Result<Vec<u64>>>()?;
    Ok((test_value, operands))
}

fn is_equation_possible(test_value: u64, operands: &Vec<u64>) -> bool {
    let num_operators = operands.len() - 1;
    iter_operator_combinations(num_operators).any(|operators| {
        if let Some(right) = compute_equation(operands, &operators, test_value) {
            // print_eq(test_value, &operands, &operators);
            // if test_value == right {
            //     print!("  *** OK ***")
            // } else {
            //     print!("  *** BAD ***  right={right:#?}");
            // }
            test_value == right
        } else {
            // print_eq(test_value, &operands, &operators);
            // print!("  *** BAD ***: above");
            false
        }
    })
}

fn iter_operator_combinations(num_operators: usize) -> Box<dyn Iterator<Item = Vec<Operator>>> {
    Box::new(
        (0..num_operators)
            .map(|_| ALL_OPERATORS.iter())
            .multi_cartesian_product()
            .map(|vec| vec.into_iter().cloned().collect::<Vec<_>>()),
    )
}

#[derive(Clone, Debug, PartialEq)]
enum Operator {
    Add,
    Multiply,
}

impl Operator {
    fn apply(&self, left: u64, right: u64) -> u64 {
        match self {
            Operator::Add => left + right,
            Operator::Multiply => left * right,
        }
    }

    fn to_str(&self) -> &str {
        match self {
            Operator::Add => "+",
            Operator::Multiply => "*",
        }
    }
}

// static ALL_OPERATORS: [Operator; 2] = [Operator::Multiply, Operator::Add];
static ALL_OPERATORS: [Operator; 2] = [Operator::Add, Operator::Multiply];

fn compute_equation(operands: &Vec<u64>, operators: &Vec<Operator>, max: u64) -> Option<u64> {
    let mut result = Some(operands[0]);
    let ops_iter = operators.iter().zip(operands[1..].iter());
    for (operator, operand) in ops_iter {
        if let Some(acc) = result {
            let partial_result = operator.apply(acc, *operand);
            if partial_result > max {
                return None;
            }
            result = Some(partial_result);
        }
    }
    result
}

#[allow(dead_code)]
fn print_eq(test_result: u64, operands: &Vec<u64>, operators: &Vec<Operator>) {
    print!("{test_result} : {}", operands[0]);
    for (operator, operand) in operators.iter().zip(operands[1..].iter()) {
        print!(" {} {}", operator.to_str(), operand);
    }
    println!()
}

#[allow(unused_variables)]
pub fn solve2(data: &str) -> Result<i64> {
    Ok(0_i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2024/day_07_test_input.txt";

    // #[test]
    // fn test() {
    //     let data = fs::read_to_string(TEST_FILE).unwrap();
    //     let actual = solve(data.as_str()).unwrap();
    //     assert_eq!(actual, 3749);
    // }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 0);
    }

    #[rstest]
    #[case("190: 10 19", vec![Operator::Multiply], Some(190))]
    #[case("3267: 81 40 27", vec![Operator::Multiply, Operator::Add], Some(3267))]
    #[case("83: 17 5", vec![Operator::Multiply], None)]
    #[case("83: 17 5", vec![Operator::Add], Some(22))]
    #[case("156: 15 6", vec![Operator::Add], Some(21))]
    #[case("156: 15 6", vec![Operator::Multiply], Some(90))]
    #[case("292: 11 6 16 20", vec![Operator::Add, Operator::Multiply, Operator::Add], Some(292))]
    fn test_compute_equation(
        #[case] equation: &str,
        #[case] operators: Vec<Operator>,
        #[case] expected: Option<u64>,
    ) {
        let (test_value, operands) = parse_line(equation).unwrap();
        let actual = compute_equation(&operands, &operators, test_value);
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case("190: 10 19", true)]
    #[case("3267: 81 40 27", true)]
    #[case("83: 17 5", false)]
    #[case("156: 15 6", false)]
    #[case("7290: 6 8 6 15", false)]
    #[case("161011: 16 10 13", false)]
    #[case("192: 17 8 14", false)]
    #[case("21037: 9 7 18 13", false)]
    #[case("292: 11 6 16 20", true)]
    fn test_is_equation_possible(#[case] equation: &str, #[case] expected: bool) {
        let (test_value, operands) = parse_line(equation).unwrap();
        let actual = is_equation_possible(test_value, &operands);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_iter_operator_combinations() {
        let actual = iter_operator_combinations(3)
            .map(|ops| ops.iter().map(|op| op.to_str()).join(""))
            .collect::<Vec<_>>();
        assert_eq!(actual.len(), 8);
    }
}
