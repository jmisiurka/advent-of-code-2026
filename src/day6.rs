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
        for connected in input.values_mut() {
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
        let light_id = light_id.parse::<u32>()?;

        let connected = connected.split(',');
        map.entry(light_id).or_insert_with(Vec::new);

        for id in connected {
            let id = id.parse::<u32>()?;

            map.entry(id).or_insert_with(Vec::new);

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
