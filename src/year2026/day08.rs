pub fn part1(input: &str) -> String {
    let mut iter = input.split_whitespace();

    let seed = iter.nth(1).unwrap();
    let start: usize = iter.nth(2).unwrap().parse().unwrap();
    let length: usize = iter.nth(2).unwrap().parse().unwrap();

    let mut passphrase: Vec<char> = seed.chars().collect();
    let mut step = 0;
    while passphrase.len() < (start + length) {
        step += 1;

        let s = step - 1;
        let e = s + step;

        for i in (s..e).rev() {
            let c = passphrase[i];
            passphrase.push(c);
        }
    }

    let code: String = passphrase[(start - 1)..(start + length - 1)]
        .iter()
        .collect();

    format!("{code}")
}

fn get_step(l0: usize, ln: usize) -> usize {
    ((1 + 8 * (ln - l0)).isqrt() - 1) / 2
}
