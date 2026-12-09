use std::fs::read_to_string;

use crate::day9::Direction::{Down, Left, Right, Up};

pub fn day9() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day9.txt")?;
    let mut grid = load_grid(&input);

    let result_part1 = day9_part1(&mut grid);
    Ok(format!("Part 1: {result_part1}"))
}

fn day9_part1(input: &mut Grid) -> usize {
    let mut grid_was_changed = true;

    let grid_height = input.height;
    let grid_width = input.width;

    while grid_was_changed {
        grid_was_changed = false;
        for y in 0..grid_height {
            for x in 0..grid_width {
                if input.layout[y][x] != '.' {
                    continue;
                }

                let connectable = input.get_connectable_directions(y, x);
                if connectable.len() == 2 {
                    let connectable = connectable.iter().map(|e| e.0).collect::<Vec<_>>();

                    if connectable.contains(&Up) && connectable.contains(&Down) {
                        input.fill_trace(y, x, '|');
                    } else if connectable.contains(&Up) && connectable.contains(&Right) {
                        input.fill_trace(y, x, 'L');
                    } else if connectable.contains(&Up) && connectable.contains(&Left) {
                        input.fill_trace(y, x, 'J');
                    } else if connectable.contains(&Down) && connectable.contains(&Right) {
                        input.fill_trace(y, x, 'F');
                    } else if connectable.contains(&Down) && connectable.contains(&Left) {
                        input.fill_trace(y, x, '7');
                    } else if connectable.contains(&Left) && connectable.contains(&Right) {
                        input.fill_trace(y, x, '-');
                    }

                    grid_was_changed = true;
                } else if connectable.iter().filter(|e| e.1 != '.').count() == 2 {
                    let connectable = connectable
                        .iter()
                        .filter(|e| e.1 != '.')
                        .map(|e| e.0)
                        .collect::<Vec<_>>();

                    if connectable.contains(&Up) && connectable.contains(&Down) {
                        input.fill_trace(y, x, '|');
                    } else if connectable.contains(&Up) && connectable.contains(&Right) {
                        input.fill_trace(y, x, 'L');
                    } else if connectable.contains(&Up) && connectable.contains(&Left) {
                        input.fill_trace(y, x, 'J');
                    } else if connectable.contains(&Down) && connectable.contains(&Right) {
                        input.fill_trace(y, x, 'F');
                    } else if connectable.contains(&Down) && connectable.contains(&Left) {
                        input.fill_trace(y, x, '7');
                    } else if connectable.contains(&Left) && connectable.contains(&Right) {
                        input.fill_trace(y, x, '-');
                    }
                }
            }
        }
    }

    input.compute_print_time()
}

#[derive(PartialEq, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Grid {
    layout: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn fill_trace(&mut self, y: usize, x: usize, trace: char) {
        self.layout[y][x] = trace;
    }

    fn get_connectable_directions(&self, y: usize, x: usize) -> Vec<(Direction, char)> {
        let mut connectable = vec![];

        if y > 0 && ['.', 'F', '7', '|'].contains(&self.layout[y - 1][x]) {
            connectable.push((Up, self.layout[y - 1][x]));
        }

        if y < self.height - 1 && ['.', 'L', 'J', '|'].contains(&self.layout[y + 1][x]) {
            connectable.push((Down, self.layout[y + 1][x]));
        }

        if x > 0 && ['.', 'F', 'L', '-'].contains(&self.layout[y][x - 1]) {
            connectable.push((Left, self.layout[y][x - 1]));
        }

        if x < self.width - 1 && ['.', '7', 'J', '-'].contains(&self.layout[y][x + 1]) {
            connectable.push((Right, self.layout[y][x + 1]));
        }

        connectable
    }

    fn compute_print_time(&self) -> usize {
        let mut total_time = 0;

        for y in 0..self.height {
            for x in 0..self.width {
                total_time += match self.layout[y][x] {
                    '.' | '#' => 0,
                    '|' => 2 * (1 + y + (1000 * x)),
                    '-' => 3 * (1 + y + (1000 * x)),
                    'F' => 5 * (1 + y + (1000 * x)),
                    '7' => 7 * (1 + y + (1000 * x)),
                    'L' => 11 * (1 + y + (1000 * x)),
                    'J' => 13 * (1 + y + (1000 * x)),
                    _ => 0,
                };
            }
        }

        total_time
    }
}

fn load_grid(input: &str) -> Grid {
    let mut layout = vec![];

    for (idx, line) in input.lines().enumerate() {
        layout.push(vec![]);
        for ch in line.chars() {
            layout[idx].push(ch);
        }
    }

    let height = layout.len();
    let width = layout[0].len();

    Grid {
        layout,
        height,
        width,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_example_case() {
        let input = "...#..
......
F...F.
L..7..
......
...#..";

        let mut grid = load_grid(input);
        let result = day9_part1(&mut grid);
        assert_eq!(result, 290521);
    }
}
