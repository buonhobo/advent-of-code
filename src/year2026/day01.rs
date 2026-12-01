use std::{cmp::Reverse, collections::HashMap};

use crate::utils::*;

impl Solution for Challenge<2026, 1, FirstPart> {
    fn solve(input: &str) -> String {
        let mut m: HashMap<u32, u32> = HashMap::new();

        for n in input.split_whitespace() {
            let n = n.parse::<u32>().expect("input should be valid");

            *m.entry(n).or_default() += 1
        }

        let mut pairs: Vec<_> = m.into_iter().collect();
        pairs.sort_unstable_by_key(|&(_, count)| Reverse(count));

        let res: u32 = pairs.iter().take(3).map(|(num, _)| num).product();

        res.to_string()
    }
}

impl Solution for Challenge<2026, 1, SecondPart> {
    fn solve(input: &str) -> String {
        let mut m: HashMap<u32, u32> = HashMap::new();

        for n in input.split_whitespace() {
            let n = n.parse::<u32>().expect("input should be valid");

            *m.entry(n).or_default() += 1
        }

        let mut pairs: Vec<_> = m.into_iter().collect();
        pairs.sort_unstable_by_key(|&(_, count)| count);

        let res: u32 = pairs.iter().take(3).map(|(num, _)| num).product();

        res.to_string()
    }
}
