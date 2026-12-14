use std::fs::read_to_string;

use regex::Regex;

pub fn day11() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day11.txt")?;
    let result_part1 = day11_part1(&input);

    Ok(format!("Part 1: {result_part1}"))
}

fn day11_part1(input: &str) -> i64 {
    let mut acc = 2026;

    let re_type_1 = Regex::new(r"acc = acc \+ ([-0-9]+)( if acc ([>|<]) ([-0-9]+))?").unwrap();
    let re_type_2 = Regex::new(r"acc = ([-0-9]+) - acc( if acc ([>|<]) ([-0-9]+))?").unwrap();

    for line in input.lines() {
        if let Some(captures) = re_type_1.captures(line) {
            if let Some(conditional) = captures.get(3) {
                let compared_value = captures.get(4).unwrap().as_str().parse::<i64>().unwrap();

                match conditional.as_str().chars().next().unwrap() {
                    '<' => {
                        if acc >= compared_value {
                            continue;
                        }
                    }
                    '>' => {
                        if acc <= compared_value {
                            continue;
                        }
                    }
                    _ => panic!("Unrecognized symbol in line {line}"),
                }
            }

            let to_be_added = captures.get(1).unwrap().as_str().parse::<i64>().unwrap();

            acc += to_be_added;
        } else if let Some(captures) = re_type_2.captures(line) {
            if let Some(conditional) = captures.get(3) {
                let compared_value = captures.get(4).unwrap().as_str().parse::<i64>().unwrap();

                match conditional.as_str().chars().next().unwrap() {
                    '<' => {
                        if acc >= compared_value {
                            continue;
                        }
                    }
                    '>' => {
                        if acc <= compared_value {
                            continue;
                        }
                    }
                    _ => panic!("Unrecognized symbol in line {line}"),
                }
            }

            let subtract_from = captures.get(1).unwrap().as_str().parse::<i64>().unwrap();

            acc = subtract_from - acc;
        }
    }

    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_example_case() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        let result = day11_part1(input);
        assert_eq!(result, 3545);
    }
}
