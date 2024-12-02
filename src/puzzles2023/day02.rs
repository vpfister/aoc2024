use anyhow::Result;

pub fn solve(data: &str) -> Result<i32> {
    let result = iter_games(data)
        .filter_map(|(game_id, total)| match total.is_ok() {
            true => Some(game_id),
            false => None,
        })
        .sum::<u32>();
    Ok(result as i32)
}

fn iter_games(data: &str) -> impl Iterator<Item = (u32, ColorCounter)> + use<'_> {
    data.lines().map(|game| {
        let colon_index = game.find(':').unwrap();
        let (header, content) = game.split_at(colon_index);
        let game_id = header
            .split(' ')
            .skip(1)
            .next()
            .unwrap()
            .parse::<u32>()
            .ok()
            .unwrap();
        let sets = &content[1..].split(';').map(|set| {
            let mut counter = ColorCounter::default();
            set.split(',')
                .map(|s| s.trim())
                .map(|color_count| {
                    let tokens = color_count.split_whitespace().collect::<Vec<_>>();
                    let color = tokens[1].trim();
                    let count = tokens[0].parse::<u32>().unwrap();
                    (color, count)
                })
                .for_each(|(color, count)| counter.set(color, count));
            counter
        });
        let total = sets.clone().fold(ColorCounter::default(), |acc, counter| {
            acc.update_max(counter)
        });
        (game_id, total)
    })
}

struct ColorCounter {
    blue: u32,
    green: u32,
    red: u32,
}

impl Default for ColorCounter {
    fn default() -> Self {
        ColorCounter {
            blue: 0,
            green: 0,
            red: 0,
        }
    }
}

impl ColorCounter {
    fn set(&mut self, color: &str, count: u32) {
        match color {
            "blue" => self.blue = count,
            "green" => self.green = count,
            "red" => self.red = count,
            _ => unreachable!(),
        }
    }

    fn update_max(&self, other: ColorCounter) -> Self {
        Self {
            blue: self.blue.max(other.blue),
            green: self.green.max(other.green),
            red: self.red.max(other.red),
        }
    }

    fn is_ok(&self) -> bool {
        self.blue <= 14 && self.green <= 13 && self.red <= 12
    }

    fn get_power(&self) -> u32 {
        self.blue * self.green * self.red
    }
}

pub fn solve2(data: &str) -> Result<i32> {
    let result = iter_games(data)
        .map(|(_, total)| total.get_power())
        .sum::<u32>();
    Ok(result as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    static TEST_FILE: &'static str = "data/year_2023/day_02_test_input.txt";

    #[test]
    fn test() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve(data.as_str()).unwrap();
        assert_eq!(actual, 8);
    }

    #[test]
    fn test_part2() {
        let data = fs::read_to_string(TEST_FILE).unwrap();
        let actual = solve2(data.as_str()).unwrap();
        assert_eq!(actual, 2286);
    }
}
