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
        let map = get_map(&input);
        let points = get_points(&map);
        let width = map.len();
        let mut count = 0;

        for (idx, (tlr, tlc)) in points.iter().enumerate() {
            // I already know that all the next points are below the current one
            for (trr, trc) in points[idx + 1..].iter() {
                if trr > tlr {
                    break;
                }
                if trr + trc >= width + tlc {
                    continue;
                }

                let side = trc - tlc;
                let blr = tlr + side;
                let blc = tlc;

                let brr = trr + side;
                let brc = trc;

                let sum = map[*tlr][*tlc] + map[*trr][*trc] + map[brr][*brc] + map[blr][*blc];

                count += (sum >> 2) as u32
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
        let width = map.len();
        let mut count = 0;

        for (idx, (tlr, tlc)) in points.iter().enumerate() {
            // I already know that all the next points are below the current one
            for (trr, trc) in points[idx + 1..].iter() {
                if trc <= tlc || *tlc < trr - tlr || trr + trc - tlc >= width {
                    continue;
                }

                let rotation = trr - tlr;
                let side = trc - tlc + rotation;
                let blr = tlr + side - rotation;
                let blc = tlc - rotation;

                let brr = trr + side - rotation;
                let brc = trc - rotation;

                let sum = map[*tlr][*tlc] + map[*trr][*trc] + map[brr][brc] + map[blr][blc];

                count += (sum >> 2) as u32
            }
        }

        count.to_string()
    }
}
