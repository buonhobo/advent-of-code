use std::collections::HashMap;

use crate::utils::*;

impl Solution for Challenge<2026, 1, FirstPart> {
    fn solve(input: &str) -> String {
        let mut m = HashMap::new();

        for n in input.split_whitespace() {
            let Ok(n) = n.parse::<u32>() else {
                continue;
            };

            let old_c = m.get(&n).unwrap_or(&0);
            let _ = m.insert(n, 1 + old_c);
        }

        let mut pairs: Vec<_> = m.into_iter().collect();
        pairs.sort_by_key(|p| -p.1);

        let res = pairs[0].0 * pairs[1].0 * pairs[2].0;

        res.to_string()
    }
}

impl Solution for Challenge<2026, 1, SecondPart> {
    fn solve(input: &str) -> String {
        let mut m = HashMap::new();

        for n in input.split_whitespace() {
            let Ok(n) = n.parse::<u32>() else {
                continue;
            };

            let old_c = m.get(&n).unwrap_or(&0);
            let _ = m.insert(n, 1 + old_c);
        }

        let mut pairs: Vec<_> = m.into_iter().collect();
        pairs.sort_by_key(|p| p.1);

        let res = pairs[0].0 * pairs[1].0 * pairs[2].0;

        res.to_string()
    }
}
