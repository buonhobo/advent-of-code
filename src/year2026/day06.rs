use std::collections::{HashMap, HashSet, VecDeque};

fn parse_line(line: &str) -> (u16, Vec<u16>) {
    let (this, others) = line.split_once("-").unwrap();
    let this = this.parse().unwrap();
    let mut others_vec = Vec::with_capacity(4);
    others_vec.extend(others.split(",").map(str::parse::<u16>).map(Result::unwrap));
    (this, others_vec)
}

pub fn part1(input: &str) -> String {
    let parsed = input.split_whitespace().map(parse_line).collect::<Vec<_>>();
    let mut lights: HashMap<u16, Vec<u16>> = HashMap::new();

    for (light, others) in parsed {
        for other in &others {
            lights
                .entry(*other)
                .and_modify(|v| v.push(light))
                .or_insert_with(|| {
                    let mut v = Vec::with_capacity(4);
                    v.push(light);
                    v
                });
        }

        lights
            .entry(light)
            .and_modify(|v| v.extend(&others))
            .or_insert(others);
    }

    let mut coordinates: HashMap<u16, Vec<u16>> = HashMap::new();

    for (light, _) in &lights {
        coordinates.insert(*light, Vec::with_capacity(4));
    }

    let extremes = lights
        .iter()
        .filter_map(|(k, v)| (v.len() == 2).then_some(*k));
    for (i, extreme) in extremes.enumerate() {
        let mut stack = VecDeque::new();
        stack.push_back((extreme, 0));
        while let Some((next, distance)) = stack.pop_front() {
            let coords = coordinates.get_mut(&next).unwrap();
            if coords.get(i).is_some() {
                continue;
            }
            coords.push(distance);
            lights
                .get(&next)
                .unwrap()
                .iter()
                .map(|n| (*n, distance + 1))
                .for_each(|elem| stack.push_back(elem));
        }
    }

    dbg!(coordinates.get(&1));
    dbg!(coordinates.get(&2));
    dbg!(coordinates.get(&3));
    dbg!(coordinates.get(&2026));

    coordinates
        .iter()
        .find(|(_, dists)| dists.iter().all(|d| *d == dists[0]))
        .unwrap()
        .0
        .to_string()
}
