use std::{collections::VecDeque, fs::read_to_string};

pub fn day10() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day10.txt")?;

    let regions = parse_regions(&input);
    for region in &regions {
        region.print();
        println!();
    }

    let result = day10_part1(&regions);

    Ok(format!("Part 1: {result}"))
}

fn day10_part1(regions: &Vec<Region>) -> usize {
    let mut total = 1;

    for region in regions {
        let mut region_sum = 0;
        let robots = region.get_robot_coords();
        for robot in robots {
            region_sum += walk_bfs(&region, robot.0, robot.1);
        }

        total *= region_sum;
    }

    total
}

// (y, x)
type Coord = (usize, usize);

#[derive(Clone)]
struct PathCell {
    coord: Coord,
    prev: Option<Box<PathCell>>,
}

fn walk_bfs(region: &Region, y_start: usize, x_start: usize) -> usize {
    let mut next_cell_queue: VecDeque<PathCell> = VecDeque::new();
    let mut visited: Vec<PathCell> = Vec::new();

    let mut end = PathCell {
        coord: (0, 0),
        prev: None,
    };

    next_cell_queue.push_back(PathCell {
        coord: (y_start, x_start),
        prev: None,
    });
    while !next_cell_queue.is_empty() {
        let cell = next_cell_queue.pop_front().unwrap();
        if region.get_cell(cell.coord) == 'S' {
            end = cell;
            break;
        }

        for adjacent_cell in region.get_adjacent_cells(cell.coord) {
            if !visited.iter().any(|v| v.coord == adjacent_cell) {
                let path_cell = PathCell {
                    coord: adjacent_cell,
                    prev: Some(Box::new(cell.clone())),
                };

                visited.push(path_cell.clone());
                next_cell_queue.push_back(path_cell);
            }
        }
    }

    let mut step_counter = 0;
    while !end.prev.is_none() {
        end = *end.prev.unwrap();
        step_counter += 1;
    }

    step_counter
}

struct Region {
    map: Vec<char>,
    height: usize,
    width: usize,
}

impl Region {
    fn get_cell(&self, cell: Coord) -> char {
        self.map[cell.0 * self.width + cell.1]
    }

    fn get_adjacent_cells(&self, cell: Coord) -> Vec<Coord> {
        let mut adjacent = Vec::new();

        if self.get_cell((cell.0, cell.1 - 1)) == '.' || self.get_cell((cell.0, cell.1 - 1)) == 'S'
        {
            adjacent.push((cell.0, cell.1 - 1));
        }
        if self.get_cell((cell.0, cell.1 + 1)) == '.' || self.get_cell((cell.0, cell.1 + 1)) == 'S'
        {
            adjacent.push((cell.0, cell.1 + 1));
        }
        if self.get_cell((cell.0 - 1, cell.1)) == '.' || self.get_cell((cell.0 - 1, cell.1)) == 'S'
        {
            adjacent.push((cell.0 - 1, cell.1));
        }
        if self.get_cell((cell.0 + 1, cell.1)) == '.' || self.get_cell((cell.0 + 1, cell.1)) == 'S'
        {
            adjacent.push((cell.0 + 1, cell.1));
        }

        adjacent
    }

    fn get_robot_coords(&self) -> Vec<Coord> {
        let mut coords: Vec<Coord> = Vec::new();

        for y in 0..self.height {
            for x in 0..self.width {
                if self.get_cell((y, x)) == '@' {
                    coords.push((y, x));
                }
            }
        }

        coords
    }

    fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{}", self.get_cell((y, x)));
            }
            println!();
        }
    }
}

fn parse_regions(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();

    let mut map = Vec::new();
    let mut line_counter = 0;

    for line in input.lines() {
        if line.is_empty() {
            let height = line_counter;
            let width = map.len() / height;
            regions.push(Region {
                map: map.clone(),
                height,
                width,
            });
            line_counter = 0;
            map.clear();
            continue;
        }

        line_counter += 1;
        for c in line.chars() {
            map.push(c);
        }
    }

    let height = line_counter;
    let width = map.len() / height;
    regions.push(Region {
        map: map,
        height,
        width,
    });

    regions
}
