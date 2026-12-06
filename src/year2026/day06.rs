use std::collections::{HashMap, HashSet};

pub fn part1(input: &str) -> String {
    let mut lights: HashMap<u16, Vec<u16>> = HashMap::new();

    for line in input.split_whitespace() {
        let (this, others) = line.split_once("-").unwrap();
        let light = this.parse().unwrap();
        let mut others_vec = Vec::with_capacity(4);
        others_vec.extend(others.split(",").map(|n| n.parse::<u16>().unwrap()));

        for other in &others_vec {
            lights
                .entry(*other)
                .or_insert_with(|| Vec::with_capacity(4))
                .push(light)
        }

        lights
            .entry(light)
            .and_modify(|v| v.extend(&others_vec))
            .or_insert(others_vec);
    }

    let mut coordinates: HashMap<u16, Vec<u16>> = HashMap::from_iter(
        lights
            .iter()
            .map(|(light, _)| (*light, Vec::with_capacity(3))),
    );

    let extremes = lights
        .iter()
        .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
        .skip(1);

    for extreme in extremes {
        let mut visited = HashSet::with_capacity(coordinates.len());
        visited.insert(extreme);

        let mut queue = Vec::with_capacity(coordinates.len());
        queue.push(extreme);

        let mut offset = 0;
        let mut distance = 0;

        loop {
            let target_offset = queue.len();
            let mut flag = false;

            while offset < target_offset {
                offset += 1;

                let current_light = queue[offset - 1];

                coordinates.get_mut(&current_light).unwrap().push(distance);

                for neighbor in &lights[&current_light] {
                    if !visited.insert(*neighbor) {
                        continue;
                    }
                    queue.push(*neighbor);
                    flag = true;
                }
            }

            if !flag {
                break;
            }

            distance += 1;
        }
    }

    // dbg!(coordinates.get(&1));
    // dbg!(coordinates.get(&2));
    // dbg!(coordinates.get(&3));
    // dbg!(coordinates.get(&2026));

    coordinates
        .iter()
        .find(|(_, dists)| dists.iter().skip(1).all(|d| *d == dists[0]))
        .unwrap()
        .0
        .to_string()
}
