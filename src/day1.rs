use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs::read_to_string,
    path::PathBuf,
};

#[derive(Clone, Copy)]
struct Node {
    id: usize,
    count: usize,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.count == other.count
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Node {}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

pub fn day1() -> anyhow::Result<String> {
    let input = load_input(PathBuf::from("./inputs/day1.txt"))?;

    let mut counter: HashMap<usize, usize> = HashMap::new();
    for line in input {
        let id = line.parse::<usize>()?;
        let count = counter.get(&id).cloned().unwrap_or(0) + 1;
        counter.insert(id, count);
    }

    let mut max_heap: BinaryHeap<Node> = BinaryHeap::new();
    let mut min_heap: BinaryHeap<Reverse<Node>> = BinaryHeap::new();
    for (id, count) in counter {
        let node = Node { id, count };
        max_heap.push(node);
        min_heap.push(Reverse(node));
    }

    let mut factor_most_common: usize = 1;
    let mut factor_least_common: usize = 1;
    for _ in 0..3 {
        factor_most_common *= max_heap.pop().unwrap().id;
        factor_least_common *= min_heap.pop().unwrap().0.id;
    }

    Ok(format!(
        "Part1: {factor_most_common}\nPart2: {factor_least_common}"
    ))
}

fn load_input(path: PathBuf) -> anyhow::Result<Vec<String>> {
    Ok(read_to_string(path)?
        .lines()
        .map(|s| s.to_owned())
        .collect::<Vec<String>>())
}
