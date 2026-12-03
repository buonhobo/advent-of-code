use std::collections::HashSet;

use crate::utils::*;

fn get_map(input: &str) -> Vec<Vec<u8>> {
    input
        .split_whitespace()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => 0,
                    '#' => 1,
                    c => panic!("{c} is not a valid input"),
                })
                .collect()
        })
        .collect()
}

impl Solution for Challenge<2026, 3, FirstPart> {
    fn solve(input: &str) -> String {
        let map = get_map(input);
        let max_side = map.len().min(map[0].len());
        let mut count = 0;
        for side in 1..max_side {
            for top_left_row in 0..(map.len() - side) {
                for top_left_col in 0..(map[0].len() - side) {
                    let sum = map[top_left_row][top_left_col]
                        + map[top_left_row + side][top_left_col]
                        + map[top_left_row][top_left_col + side]
                        + map[top_left_row + side][top_left_col + side];

                    if sum == 4 {
                        count += 1;
                    }
                }
            }
        }

        count.to_string()
    }
}

fn get_points(map: &[Vec<u8>]) -> Vec<(usize, usize)> {
    map.iter()
        .enumerate()
        .flat_map(|(row, elems)| {
            elems
                .iter()
                .enumerate()
                .filter_map(move |(col, &elem)| (elem == 1).then_some((row, col)))
        })
        .collect()
}

impl Solution for Challenge<2026, 3, SecondPart> {
    fn solve(input: &str) -> String {
        let map = get_map(&input);
        let points = get_points(&map);
        let mut count = 0;

        for (idx, (tlr, tlc)) in points.iter().enumerate() {
            // I already know that all the next points are below the current one
            let candidates = points[idx..].iter().filter(|(_, c)| c > tlc);
            for (trr, trc) in candidates {
                let rotation = trr - tlr;
                let side = trc - tlc + rotation;
                let blr = tlr + side - rotation;
                let blc = tlc - rotation;
                let brr = trr + side - rotation;
                let brc = trc - rotation;

                let sum = map.get(*trr).and_then(|r| r.get(*trc)).unwrap_or(&0)
                    + map.get(*tlr).and_then(|r| r.get(*tlc)).unwrap_or(&0)
                    + map.get(blr).and_then(|r| r.get(blc)).unwrap_or(&0)
                    + map.get(brr).and_then(|r| r.get(brc)).unwrap_or(&0);

                count += (sum >> 2) as u32
            }
        }

        count.to_string()
    }
}
