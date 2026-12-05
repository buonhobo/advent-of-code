use std::collections::HashSet;

type Num = u32;

#[derive(Debug)]
enum Button {
    Sim(Num),
    Mul(Num),
    Div(Num),
    Sub(Box<str>, Box<str>),
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &str) -> Self {
        let inner = input.strip_circumfix("[", "]").unwrap();
        match inner.chars().next().unwrap() {
            '*' => Self::Mul(inner[1..].parse().unwrap()),
            '/' => Self::Div(inner[1..].parse().unwrap()),
            'o' => Self::Oct,
            'b' => Self::Bksp,
            _ => {
                let mut split = inner.split("->");
                let first = split.next().unwrap();
                if let Some(second) = split.next() {
                    Self::Sub(first.into(), second.into())
                } else {
                    Self::Sim(first.parse().unwrap())
                }
            }
        }
    }

    fn press(&self, input: Num) -> Option<Num> {
        let result = match self {
            Button::Sim(n) => input * (10 as Num).pow(n.ilog10() + 1) + n,
            Button::Mul(m) if input > 0 => input * m,
            Button::Div(d) if input > 0 => input / d,
            Button::Sub(from, to) => {
                let stringed = input.to_string();
                if stringed.contains(from.as_ref()) {
                    stringed.replace(from.as_ref(), to).parse().unwrap()
                } else {
                    return None;
                }
            }
            Button::Oct if input > 0 => format!("{input:o}").parse().unwrap(),
            Button::Bksp if input >= 10 => input / 10,
            _ => return None,
        };
        if result > 9999 {
            return None;
        }
        Some(result)
    }
}

pub fn part1(input: &str) -> String {
    let btns: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut lifo: Vec<_> = vec![(0, 0u8)];
    let mut numbers: HashSet<_> = HashSet::new();

    while let Some((number, depth)) = lifo.pop() {
        numbers.insert(number);
        if depth < 3 {
            let candidates = btns.iter().filter_map(|b| b.press(number));
            for candidate in candidates {
                lifo.push((candidate, depth + 1));
            }
        }
    }

    return numbers.iter().sum::<Num>().to_string();
}

pub fn part2(input: &str) -> String {
    let btns: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut stack: Vec<Num> = vec![0];
    let mut visited: Vec<bool> = vec![false; 10000];
    let mut total = 0;

    while let Some(number) = stack.pop() {
        if visited[number as usize] {
            continue;
        }
        visited[number as usize] = true;
        total += number;
        let candidates = btns.iter().filter_map(|b| b.press(number));
        stack.extend(candidates);
    }

    return total.to_string();
}

pub fn part1_bis(input: &str) -> String {
    let btns: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut stack: Vec<(Num, u8)> = vec![(0, 0)];
    let mut visited: Vec<u8> = vec![0; 10000];

    while let Some((number, depth)) = stack.pop() {
        visited[number as usize] = 1;
        let candidates = btns.iter().filter_map(|b| b.press(number));
        if depth == 2 {
            candidates.for_each(|c| {
                visited[c as usize] = 1;
            });
        } else {
            let states = candidates.map(|c| (c, depth + 1));
            stack.extend(states);
        }
    }

    return visited
        .iter()
        .enumerate()
        .fold(0, |sum, (idx, &vis)| sum + idx * vis as usize)
        .to_string();
}

pub fn part2_iter(input: &str) -> String {
    let btns: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut visited: Vec<bool> = vec![false; 10000];
    let mut queue = vec![0];
    let mut buttons_offset = vec![0; btns.len()];
    visited[0] = true;

    loop {
        let mut flag = false;
        for selected_button in 0..btns.len() {
            let offset = &mut buttons_offset[selected_button];
            let target_offset = queue.len();
            while *offset < target_offset {
                *offset += 1;
                let Some(target) = btns[selected_button].press(queue[*offset - 1]) else {
                    continue;
                };
                if visited[target as usize] {
                    continue;
                }
                flag = true;
                visited[target as usize] = true;
                queue.push(target);
            }
        }
        if !flag {
            return queue.iter().sum::<u32>().to_string();
        }
    }
}

pub fn part1_iter(input: &str) -> String {
    let btns: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut visited: Vec<bool> = vec![false; 10000];
    let mut queue = vec![(0, 0)];
    let mut buttons_offset = vec![0; btns.len()];
    visited[0] = true;

    loop {
        let mut flag = false;
        for selected_button in 0..btns.len() {
            let offset = &mut buttons_offset[selected_button];
            let target_offset = queue.len();
            while *offset < target_offset {
                *offset += 1;
                let (number, depth) = queue[*offset - 1];
                let Some(target) = btns[selected_button].press(number) else {
                    continue;
                };
                flag = true;
                if depth < 2 {
                    queue.push((target, depth + 1));
                }
                visited[target as usize] = true;

                // println!(
                //     "pressed {:?} on {number} and got {target}",
                //     btns[selected_button]
                // )
            }
        }
        if !flag {
            return visited
                .iter()
                .enumerate()
                .fold(0, |sum, (idx, &vis)| sum + idx * (vis as usize))
                .to_string();
        }
    }
}
