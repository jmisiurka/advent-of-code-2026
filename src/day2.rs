use std::{collections::HashMap, fs::read_to_string};

use anyhow::anyhow;

pub fn day2() -> anyhow::Result<String> {
    let program = load_input("inputs/day2.txt")?;
    let steps_part1 = day2_part1_impl(&program);
    let steps_part2 = day2_part2_impl(&program);
    Ok(format!("Part 1: {steps_part1}\nPart 2: {steps_part2}"))
}

fn day2_part1_impl(input: &str) -> usize {
    let mut pattern = "roygbv".chars().cycle();
    pattern.next(); // start at the first one

    let mut step_counter = 0;
    for command in input.chars() {
        loop {
            let next = pattern.next().unwrap();
            step_counter += 1;
            if next == command {
                break;
            }
        }
    }

    step_counter
}

fn day2_part2_impl(input: &str) -> usize {
    let pattern: Vec<_> = "roygbv".chars().collect();
    let mut position = 0;

    let mut command_counts = HashMap::new();
    for command in input.chars() {
        let count = input.chars().filter(|&c| c == command).count();
        command_counts.insert(command, count);
    }

    let mut step_sum = 0;

    while command_counts.values().sum::<usize>() != 0 {
        // find furthest color
        let mut dist = 6;
        loop {
            let color = pattern[(position + dist) % 6];
            let count = command_counts.get(&color).unwrap_or(&0);
            // search for operations for the furthest color
            if count != &0 {
                position = (position + dist) % 6;

                // jump to color from current position
                step_sum += dist;
                // jump to self count - 1 times
                step_sum += (count - 1) * 6;

                // remove (same as set to 0)
                command_counts.remove_entry(&color);
                break;
            } else {
                dist -= 1;
            }
        }
    }

    step_sum
}

fn load_input(path: &str) -> anyhow::Result<String> {
    read_to_string(path).map_err(|e| anyhow!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_simple_case_1() {
        let steps = day2_part1_impl("roygbv");
        assert_eq!(steps, 11);
    }

    #[test]
    fn part_1_simple_case_2() {
        let steps = day2_part1_impl("vbgyor");
        assert_eq!(steps, 30);
    }

    #[test]
    fn part_1_simple_case_3() {
        let steps = day2_part1_impl("vvvvvv");
        assert_eq!(steps, 35);
    }

    #[test]
    fn part_2_simple_case_1() {
        let steps = day2_part2_impl("vrvbvg");
        assert_eq!(steps, 33);
    }

    #[test]
    fn part_2_simple_case_2() {
        let steps = day2_part2_impl("groovyyoyo");
        assert_eq!(steps, 55);
    }

    #[test]
    fn part_2_simple_case_3() {
        let steps = day2_part2_impl("roygbvroygbvroygbv");
        assert_eq!(steps, 103);
    }
}
