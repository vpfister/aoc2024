// #[allow(unused)]
use anyhow::Result;

pub fn solve(data: &str) -> Result<i32> {
    println!("Hello from day 1 ({})", data.len());
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DATA: &str = "1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet";
    #[test]
    fn test_day() {
        assert_eq!(solve(DATA).unwrap(), 0);
    }
}
