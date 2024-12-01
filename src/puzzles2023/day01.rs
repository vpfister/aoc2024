// #[allow(unused)]
use anyhow::Result;

pub fn solve(data: &str)  -> Result<String> {
    println!("Hello from day 1 ({})", data.len());
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    const DATA : &str = "1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet";
    #[test]
    fn test_day() {
        assert_eq!(solve(DATA).unwrap(), "");
    }
}