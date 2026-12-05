use std::{fmt::Display, fs::read_to_string};

pub fn day5() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day5.txt")?;
    let input = get_allowed_operations(&input);
    let result_part1 = day5_part1(&input);
    let result_part2 = day5_part2(&input);

    Ok(format!("Part 1: {result_part1}\nPart 2: {result_part2}"))
}

enum Operation {
    Append { value: u32 },
    Multiply { by: u32 },
    Divide { by: u32 },
    Replace { from: u32, to: u32 },
    Octal,
    Backspace,
}

impl Operation {
    pub fn apply_to(&self, number: u32) -> u32 {
        match self {
            Operation::Append { value } => {
                if number == 0 {
                    *value
                } else {
                    number * 10 + value
                }
            }
            Operation::Multiply { by } => number * by,
            Operation::Divide { by } => number / by,
            Operation::Replace { from, to } => {
                let num_str = format!("{number}");
                let num_str = num_str.replace(&format!("{from}"), &format!("{to}"));
                num_str.parse::<u32>().unwrap()
            }
            Operation::Octal => {
                if number == 0 {
                    return 0;
                }

                let mut remainders = String::new();
                let mut number = number;
                while number != 0 {
                    remainders.push(char::from_digit(number % 8, 8).unwrap());
                    number /= 8;
                }

                let reversed = remainders.chars().rev().collect::<String>();
                reversed.parse::<u32>().unwrap()
            }
            Operation::Backspace => {
                if number < 10 {
                    0
                } else {
                    number / 10
                }
            }
        }
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::Append { value } => write!(f, "[{value}]"),
            Operation::Multiply { by } => write!(f, "[*{by}]"),
            Operation::Divide { by } => write!(f, "[/{by}]"),
            Operation::Replace { from, to } => write!(f, "[{from}->{to}]"),
            Operation::Octal => write!(f, "[oct]"),
            Operation::Backspace => write!(f, "[bksp]"),
        }
    }
}

#[derive(Clone)]
struct ReachableNumber {
    num: u32,
    path: String,
}

impl ReachableNumber {
    pub fn new(num: u32, path: String) -> Self {
        Self { num, path }
    }
}

fn day5_part1(input: &Vec<Operation>) -> u32 {
    let mut reached_numbers = vec![ReachableNumber::new(0, String::new())];

    let mut numbers_to_consider = reached_numbers.to_vec();
    for _ in 0..3 {
        let mut new_numbers: Vec<ReachableNumber> = vec![];
        for number in &numbers_to_consider {
            for operation in input {
                let result = operation.apply_to(number.num);
                if !reached_numbers.iter().any(|n| n.num == result)
                    && !new_numbers.iter().any(|n| n.num == result)
                {
                    let path = number.path.clone() + &format!(" {operation}");
                    new_numbers.push(ReachableNumber::new(result, path))
                }
            }
        }

        numbers_to_consider = new_numbers.to_vec();
        reached_numbers.append(&mut new_numbers);
    }

    reached_numbers.iter().map(|n| n.num).sum()
}

fn day5_part2(input: &Vec<Operation>) -> u32 {
    let mut reached_numbers = vec![ReachableNumber::new(0, String::new())];

    let mut numbers_to_consider = reached_numbers.to_vec();
    while !numbers_to_consider.is_empty() {
        let mut new_numbers: Vec<ReachableNumber> = vec![];
        for number in numbers_to_consider {
            for operation in input {
                let result = operation.apply_to(number.num);
                if !reached_numbers.iter().any(|n| n.num == result)
                    && !new_numbers.iter().any(|n| n.num == result)
                    && result < 10_000
                {
                    let path = number.path.clone() + &format!(" {operation}");
                    new_numbers.push(ReachableNumber::new(result, path))
                }
            }
        }

        numbers_to_consider = new_numbers.to_vec();
        reached_numbers.append(&mut new_numbers);
    }

    reached_numbers.iter().map(|n| n.num).sum()
}

fn get_allowed_operations(input: &str) -> Vec<Operation> {
    let mut buttons = vec![];
    let operations = input
        .split(" ")
        .map(|o| o.trim_start_matches('[').trim_end_matches(']'));
    for operation in operations {
        if operation == "oct" {
            buttons.push(Operation::Octal);
        } else if operation == "bksp" {
            buttons.push(Operation::Backspace);
        } else if operation.contains("->") {
            let chars: Vec<_> = operation.chars().collect();
            let from = chars[0].to_digit(10).unwrap();
            let to = chars[3].to_digit(10).unwrap();

            buttons.push(Operation::Replace { from, to });
        } else if operation.starts_with('*') {
            let by = operation.chars().collect::<Vec<char>>()[1]
                .to_digit(10)
                .unwrap();

            buttons.push(Operation::Multiply { by });
        } else if operation.starts_with('/') {
            let by = operation.chars().collect::<Vec<char>>()[1]
                .to_digit(10)
                .unwrap();

            buttons.push(Operation::Divide { by });
        } else {
            let num = operation.parse::<u32>().unwrap();

            buttons.push(Operation::Append { value: num });
        }
    }

    buttons
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_example_case_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let input = get_allowed_operations(&input);

        let result = day5_part1(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn should_handle_example_case_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let input = get_allowed_operations(&input);

        let result = day5_part2(&input);
        assert_eq!(result, 35332647);
    }
}
