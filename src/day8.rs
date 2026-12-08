use std::fs::read_to_string;

use regex::Regex;

pub fn day8() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day8.txt")?;
    let (seed, start, length) = parse_input(&input)?;
    let result_part1 = day8_part1(&seed, start, length);

    Ok(format!("Part 1: {result_part1}"))
}

fn day8_part1(seed: &str, start: usize, length: usize) -> String {
    let mut seed = seed.to_owned();

    let mut step = 1;
    while seed.len() < start + length {
        let slice = seed[step - 1..2 * step - 1]
            .chars()
            .rev()
            .collect::<String>();
        seed.push_str(&slice);
        step += 1;
    }

    seed[start - 1..start + length - 1].to_owned()
}

fn parse_input(input: &str) -> anyhow::Result<(String, usize, usize)> {
    let seed_regex = Regex::new("Seed: ([a-z]+)")?;
    let regex = Regex::new(".+: ([0-9]+)")?;
    let mut input = input.lines();

    let seed = seed_regex
        .captures(input.next().unwrap())
        .unwrap()
        .iter()
        .nth(1)
        .unwrap()
        .unwrap()
        .as_str()
        .to_owned();
    let start = regex
        .captures(input.next().unwrap())
        .unwrap()
        .iter()
        .nth(1)
        .unwrap()
        .unwrap()
        .as_str()
        .parse::<usize>()?;
    let length = regex
        .captures(input.next().unwrap())
        .unwrap()
        .iter()
        .nth(1)
        .unwrap()
        .unwrap()
        .as_str()
        .parse::<usize>()?;

    Ok((seed, start, length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_example_case() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";

        let (seed, start, length) = parse_input(input).unwrap();
        let result = day8_part1(&seed, start, length);
        assert_eq!(result, "dceacbed");
    }
}
