use std::fs::read_to_string;

use regex::Regex;

pub fn day7() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day7.txt")?;
    let map = parse_input(&input)?;
    let result_part_1 = day7_part1(map)?;

    Ok(format!("Part 1: {},{}", result_part_1.x, result_part_1.y))
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Coordinates {
    x: i32,
    y: i32,
}

#[derive(Clone, Debug)]
enum Instruction {
    Exact {
        coordinates: Coordinates,
    },
    Relative {
        delta: Coordinates,
        reference: String,
    },
    Between {
        reference_a: String,
        reference_b: String,
    },
}

#[derive(Debug)]
struct Location {
    id: String,
    instruction: Instruction,
    coordinates: Option<Coordinates>,
}

struct Map {
    locations: Vec<Location>,
}

impl Map {
    fn resolve(&mut self, id: &str) {
        let index = self.locations.iter().position(|l| l.id == id).unwrap();

        if self.locations[index].coordinates.is_some() {
            return;
        }

        let instruction = self.locations[index].instruction.clone();

        let coordinates = match instruction {
            Instruction::Exact { coordinates } => coordinates,
            Instruction::Relative { delta, reference } => {
                self.resolve(&reference);

                let reference = self
                    .locations
                    .iter()
                    .find(|l| l.id == reference)
                    .unwrap()
                    .coordinates
                    .expect("Coordinates not resolved");

                Coordinates {
                    x: reference.x + delta.x,
                    y: reference.y + delta.y,
                }
            }
            Instruction::Between {
                reference_a,
                reference_b,
            } => {
                self.resolve(&reference_a);
                self.resolve(&reference_b);

                let a = self
                    .locations
                    .iter()
                    .find(|l| l.id == reference_a)
                    .unwrap()
                    .coordinates
                    .expect("Coordinates not resolved");
                let b = self
                    .locations
                    .iter()
                    .find(|l| l.id == reference_b)
                    .unwrap()
                    .coordinates
                    .expect("Coordinates not resolved");

                Coordinates {
                    x: (a.x + b.x) / 2,
                    y: (a.y + b.y) / 2,
                }
            }
        };

        self.locations[index].coordinates = Some(coordinates);
    }

    fn get_coordinates(&mut self, id: &str) -> Coordinates {
        let index = self.locations.iter().position(|l| l.id == id).unwrap();

        if self.locations[index].coordinates.is_none() {
            self.resolve(id);
        }

        return self.locations[index].coordinates.unwrap();
    }
}

fn day7_part1(mut input: Map) -> anyhow::Result<Coordinates> {
    let shovel_id = "SHOVEL";

    let shovel_coordinates = input.get_coordinates(shovel_id);

    Ok(shovel_coordinates)
}

fn parse_input(input: &str) -> anyhow::Result<Map> {
    let exact_regex = Regex::new("([A-Z]+) is at ([0-9]+),([0-9]+)")?;
    let relative_regex = Regex::new("([A-Z]+) is ([-+0-9]+),([-+0-9]+) from ([A-Z]+)")?;
    let between_regex = Regex::new("([A-Z]+) is between ([A-Z]+) and ([A-Z]+)")?;

    let mut locations = Vec::new();

    for line in input.lines() {
        if let Some(captures) = exact_regex.captures(line) {
            let id = captures.get(1).unwrap().as_str().to_owned();
            let x = captures.get(2).unwrap().as_str().parse::<i32>()?;
            let y = captures.get(3).unwrap().as_str().parse::<i32>()?;

            let instruction = Instruction::Exact {
                coordinates: Coordinates { x, y },
            };
            locations.push(Location {
                id,
                instruction,
                coordinates: None,
            });
        } else if let Some(captures) = relative_regex.captures(line) {
            let id = captures.get(1).unwrap().as_str().to_owned();
            let x = captures.get(2).unwrap().as_str().parse::<i32>()?;
            let y = captures.get(3).unwrap().as_str().parse::<i32>()?;

            let reference = captures.get(4).unwrap().as_str().to_owned();

            let instruction = Instruction::Relative {
                delta: Coordinates { x, y },
                reference,
            };
            locations.push(Location {
                id,
                instruction,
                coordinates: None,
            });
        } else if let Some(captures) = between_regex.captures(line) {
            let id = captures.get(1).unwrap().as_str().to_owned();
            let reference_a = captures.get(2).unwrap().as_str().to_owned();
            let reference_b = captures.get(3).unwrap().as_str().to_owned();

            let instruction = Instruction::Between {
                reference_a,
                reference_b,
            };
            locations.push(Location {
                id,
                instruction,
                coordinates: None,
            });
        }
    }

    Ok(Map { locations })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_example_case() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        let map = parse_input(input).unwrap();
        let result = day7_part1(map).unwrap();
        assert_eq!(result, Coordinates { x: 10185, y: 13797 });
    }
}
