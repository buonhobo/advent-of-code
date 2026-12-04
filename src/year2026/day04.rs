use std::ops::Rem;

pub fn part1_check1(input: &str) -> String {
    let mut count = 0;
    for word in input.split_whitespace() {
        for size in 1..=word.len() {
            if check_size1(&word, size) {
                count += size;
                break;
            }
        }
    }
    return count.to_string();
}

pub fn part1_check2(input: &str) -> String {
    let mut count = 0;
    for word in input.split_whitespace() {
        let chars: Vec<_> = word.chars().collect();
        for size in 1..=word.len() {
            if check_size2(&chars, size) {
                count += size;
                break;
            }
        }
    }
    return count.to_string();
}

fn check_size1(word: &str, size: usize) -> bool {
    let mut substr: Vec<_> = word[0..size].chars().collect(); // We make a mutable array of chars representing the substring
    for (idx, char) in word.chars().enumerate() {
        let current = substr[idx.rem(size)];
        match (current, char) {
            (_, '?') => continue,                  // ? matches with anything
            ('?', c) => substr[idx.rem(size)] = c, // This collapses the ? into an actual character
            (a, b) if a == b => continue,
            _ => return false,
        }
    }
    return true;
}

pub fn part2_check2(input: &str) -> String {
    let mut count = 0;
    let word: Vec<_> = input.replace("\n", "").chars().collect();
    for size in 1..=word.len() {
        if check_size2(&word, size) {
            count += size;
            break;
        }
    }
    return count.to_string();
}

pub fn part2_check1(input: &str) -> String {
    let mut count = 0;
    let word = input.replace("\n", "");
    for size in 1..=word.len() {
        if check_size1(&word, size) {
            count += size;
            break;
        }
    }
    return count.to_string();
}

fn check_size2(word: &[char], size: usize) -> bool {
    for i in 0..size {
        // For each character in the substring
        let mut prev = word[i]; // This starts as a '?' but it gets assigned to the first non-? character it's matched against
        for j in (i + size..word.len()).step_by(size) {
            // We check all corresponding characters
            let current = word[j];
            prev = match (prev, current) {
                (_, '?') => continue, // ? matches with anything
                ('?', x) => x,        // This collapses the ? into an actual character
                (a, b) if a == b => continue,
                _ => return false,
            };
        }
    }
    return true;
}
