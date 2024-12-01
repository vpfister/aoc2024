use anyhow::Result;

pub fn solve(data: &str) -> Result<String> {
    let values = data
        .lines()
        .map(|s| {
            s
                .split_whitespace()
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<i32>>()
        })
        .collect::<Vec<_>>();
    let mut v0 = values.iter().map(|row| row[0]).collect::<Vec<i32>>();
    let mut v1 = values.iter().map(|row| row[1]).collect::<Vec<i32>>();
    v0.sort();
    v1.sort();
    let sum: i32 = core::iter::zip(v0.iter(), v1.iter())
        .map(|(x0, x1)| i32::abs(x0 - x1))
        .sum();
    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let input = "3   4
4   3
2   5
1   3
3   9
3   3";
        let actual: u32 = solve(input).unwrap().parse().unwrap();
        assert_eq!(actual, 11);
    }
}