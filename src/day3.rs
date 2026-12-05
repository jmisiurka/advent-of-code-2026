use std::fs::read;

#[derive(PartialEq, Debug)]
struct Map {
    cells: Vec<bool>,
    width: usize,
    height: usize,
}

impl Map {
    fn check_cell(&self, point: &Point) -> bool {
        self.cells[point.y * self.width + point.x]
    }
}

pub fn day3() -> anyhow::Result<String> {
    let input = read("inputs/day3.txt")?;
    let map = load_input(&input)?;
    let result_part_1 = day3_part1(&map);
    let result_part_2 = day3_part2(&map);
    Ok(format!("Part 1: {result_part_1}\nPart 2: {result_part_2}"))
}

struct Point {
    y: usize,
    x: usize,
}

impl Point {
    fn from(f_point: &PointFloat) -> Self {
        Self {
            y: f_point.y as usize,
            x: f_point.x as usize,
        }
    }
}

fn day3_part1(map: &Map) -> usize {
    let mut squares = 0;

    // go over all diagonals, starting at (height - 1; 0), ending at (0, width - 1)
    for i in 0..(map.width + map.height - 1) {
        let trees = get_trees_on_diagonal(
            map,
            map.height.saturating_sub(i).saturating_sub(1),
            (i + 1).saturating_sub(map.width),
        );

        for a in 0..trees.len() {
            for b in a + 1..trees.len() {
                // a - top left coordinate
                // b - bottom right coordinate
                // top_right = (a.y, b.x)
                // bottom_left = (a.x, b.y)
                let top_right = Point {
                    y: trees[a].y,
                    x: trees[b].x,
                };
                let bottom_left = Point {
                    x: trees[a].x,
                    y: trees[b].y,
                };
                if map.check_cell(&top_right) && map.check_cell(&bottom_left) {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[derive(Clone, PartialEq)]
struct PointFloat {
    y: f32,
    x: f32,
}

fn day3_part2(map: &Map) -> usize {
    let mut squares = 0;

    let mut trees = vec![];
    for y in 0..map.height {
        for x in 0..map.width {
            let point = Point { y, x };
            if map.check_cell(&point) {
                trees.push(point);
            }
        }
    }

    for tree_a in trees.iter() {
        let tree_a = PointFloat {
            y: tree_a.y as f32,
            x: tree_a.x as f32,
        };
        for tree_b in trees.iter() {
            let tree_b = PointFloat {
                y: tree_b.y as f32,
                x: tree_b.x as f32,
            };

            // only consider cases where a is north-west (or strictly north) of b to avoid repeating squares
            if tree_a.y > tree_b.y || tree_a.x >= tree_b.x || tree_a == tree_b {
                continue;
            }

            // find mid-point
            let mid_point = PointFloat {
                y: ((tree_a.y + tree_b.y) / 2.0).abs(),
                x: ((tree_a.x + tree_b.x) / 2.0).abs(),
            };

            // find distances from center in y and x axes
            let delta_y = mid_point.y - tree_a.y;
            let delta_x = mid_point.x - tree_a.x;

            if (mid_point.y + delta_x) >= map.height as f32
                || (mid_point.y + delta_x) < 0.0
                || (mid_point.y - delta_x) >= map.height as f32
                || (mid_point.y - delta_x) < 0.0
                || (mid_point.x + delta_y) >= map.width as f32
                || (mid_point.x + delta_y) < 0.0
                || (mid_point.x - delta_y) >= map.width as f32
                || (mid_point.x - delta_y) < 0.0
            {
                continue;
            }

            // find all corners (including tree_a and tree_b)
            let corners: Vec<PointFloat> = vec![
                tree_a.clone(),
                tree_b,
                PointFloat {
                    y: mid_point.y - delta_x,
                    x: mid_point.x + delta_y,
                },
                PointFloat {
                    y: mid_point.y + delta_x,
                    x: mid_point.x - delta_y,
                },
            ];
            if corners
                .iter()
                .any(|c| c.x.fract() != 0.0 || c.y.fract() != 0.0)
            {
                continue;
            }

            let corners: Vec<Point> = corners.iter().map(Point::from).collect();

            if corners.iter().all(|c| map.check_cell(c)) {
                squares += 1;
            }
        }
    }

    squares
}

/// This function returns coordinates of all trees on a diagonal going from beginning coordinates to bottom-left until
/// end of the map
///
/// # Input parameters
/// map - map to search for trees on \
/// y - starting y coordinnate \
/// x - starting x coordinate
fn get_trees_on_diagonal(map: &Map, mut y: usize, mut x: usize) -> Vec<Point> {
    let mut trees: Vec<Point> = Vec::new();

    while y < map.height && x < map.width {
        let point = Point { y, x };
        if map.check_cell(&point) {
            trees.push(point);
        }
        y += 1;
        x += 1;
    }

    trees
}

fn load_input(input: &Vec<u8>) -> anyhow::Result<Map> {
    let mut cells = Vec::with_capacity(input.len());
    let mut height = 1;
    let width = input.iter().position(|&c| c as char == '\n').unwrap_or(0);

    for &c in input {
        match c as char {
            '.' => cells.push(false),
            '#' => cells.push(true),
            '\n' => height += 1,
            _ => break, // EOF
        }
    }

    Ok(Map {
        cells,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_correctly_read_map() {
        let input = String::from("#..#\n.##.\n.##.\n#..#");

        let target_cells = vec![
            true, false, false, true, // row 0
            false, true, true, false, // row 1
            false, true, true, false, // row 2
            true, false, false, true, // row 3
        ];

        let target = Map {
            cells: target_cells,
            width: 4,
            height: 4,
        };

        let result = load_input(&input.bytes().collect()).unwrap();
        assert_eq!(target, result);
    }

    #[test]
    fn part_1_should_handle_example_case() {
        let input = String::from("#..#\n.##.\n.##.\n#..#");

        let map = load_input(&input.bytes().collect()).unwrap();

        let result = day3_part1(&map);
        assert_eq!(result, 2);
    }

    #[test]
    fn part_2_should_handle_example_case() {
        let input = String::from("#######\n#######\n#######\n#######\n#######\n#######\n#######");

        let map = load_input(&input.bytes().collect()).unwrap();

        let result = day3_part2(&map);
        assert_eq!(result, 196);
    }
}
