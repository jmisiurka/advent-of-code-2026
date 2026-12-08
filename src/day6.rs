use anyhow::anyhow;
use std::{collections::HashMap, fs::read_to_string};

pub fn day6() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day6.txt")?;
    let input = make_connections_map(&input)?;

    let result_part_1 = day6_part1(&mut input.clone())?;

    Ok(format!("Part 1: {result_part_1}"))
}

fn day6_part1(input: &mut HashMap<u32, Vec<u32>>) -> anyhow::Result<u32> {
    // peel external layers until just one ID is left
    while input.keys().count() > 1 {
        // external layers have either 2 (corners) or 3 (walls) connections
        let border = input
            .extract_if(|_, v| v.len() < 4)
            .collect::<HashMap<_, _>>();

        // remove border lights from remaining connections, leaving the n+1 layer as the border
        for (_, connected) in input.iter_mut() {
            for id in border.keys() {
                connected
                    .extract_if(0..connected.len(), |x| x == id)
                    .for_each(drop);
            }
        }
    }

    assert!(input.keys().len() == 1);

    let id = input
        .keys()
        .next()
        .ok_or(anyhow!("No ID left after peeling the borders"))?;

    Ok(*id)
}

fn make_connections_map(input: &str) -> anyhow::Result<HashMap<u32, Vec<u32>>> {
    let mut map = HashMap::new();

    for line in input.lines() {
        let (light_id, connected) = line.split_once('-').ok_or(anyhow!("Failed to split"))?;
        let light_id = u32::from_str_radix(light_id, 10)?;

        let connected = connected.split(',');
        if !map.contains_key(&light_id) {
            map.insert(light_id, vec![]);
        }

        for id in connected {
            let id = u32::from_str_radix(id, 10)?;

            if !map.contains_key(&id) {
                map.insert(id, vec![]);
            }

            map.get_mut(&light_id)
                .ok_or(anyhow!("Failed to get entry for {light_id}"))?
                .push(id);
            map.get_mut(&id)
                .ok_or(anyhow!("Failed to get entry for {id}"))?
                .push(light_id);
        }
    }

    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn should_correctly_parse_input() {
    //     let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    //     let map = make_connections_map(&input).unwrap();
    // }
}
