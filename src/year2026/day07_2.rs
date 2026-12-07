use std::collections::{HashMap, VecDeque};

#[derive(Clone, Debug)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    fn from_str(coords: &str) -> Self {
        let (x, y) = coords.split_once(",").unwrap();
        Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    }

    fn get_diff_to(&self, Position { x, y }: &Position) -> Difference {
        Difference {
            dx: x - self.x,
            dy: y - self.y,
        }
    }

    fn midpoint(&self, Position { x, y }: &Position) -> Position {
        Self {
            x: self.x.midpoint(*x),
            y: self.y.midpoint(*y),
        }
    }
}

#[derive(Clone)]
struct Difference {
    dx: i32,
    dy: i32,
}

impl Difference {
    fn from_str(coords: &str) -> Self {
        let (x, y) = coords.split_once(",").unwrap();
        Self {
            dx: x.parse().unwrap(),
            dy: y.parse().unwrap(),
        }
    }

    fn reverse(&self) -> Self {
        Self {
            dx: -self.dx,
            dy: -self.dy,
        }
    }

    fn apply_to(&self, position: &Position) -> Position {
        Position {
            x: position.x + self.dx,
            y: position.y + self.dy,
        }
    }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
struct Id(u16);

#[derive(Clone)]
struct Between {
    from: Id,
    middle: Id,
    to: Id,
}

#[derive(Clone)]
struct Delta {
    from: Id,
    diff: Difference,
    to: Id,
}

#[derive(Clone)]
struct At {
    name: Id,
    position: Position,
}

#[derive(Clone)]
enum Instruction {
    At(At),
    Delta(Delta),
    Between(Between),
}

fn get_id(name: &str, registry: &mut HashMap<String, Id>, count: &mut u16) -> Id {
    registry
        .entry(name.to_owned())
        .or_insert_with(|| {
            *count += 1;
            Id(*count)
        })
        .clone()
}

impl Instruction {
    fn from_str(input: &str, registry: &mut HashMap<String, Id>, count: &mut u16) -> Self {
        let mut tokens = input.split_whitespace();
        let name = tokens.next().unwrap();
        let name_id = get_id(name, registry, count);
        let _is = tokens.next();
        return match tokens.next().unwrap() {
            "at" => {
                let coords = tokens.next().unwrap();
                Instruction::At(At {
                    name: name_id,
                    position: Position::from_str(coords),
                })
            }
            "between" => {
                let first = tokens.next().unwrap();
                let from = get_id(first, registry, count);
                let _and = tokens.next().unwrap();
                let second = tokens.next().unwrap();
                let to = get_id(second, registry, count);
                Instruction::Between(Between {
                    from,
                    middle: name_id,
                    to,
                })
            }
            diff => {
                let _from = tokens.next().unwrap();
                let point = tokens.next().unwrap();
                let point_id = get_id(point, registry, count);
                let diff = Difference::from_str(diff);
                Instruction::Delta(Delta {
                    from: point_id,
                    diff,
                    to: name_id,
                })
            }
        };
    }

    fn get_members(&self) -> Vec<Id> {
        match self {
            Instruction::At(At { name, position: _ }) => vec![*name],
            Instruction::Delta(Delta { from, diff: _, to }) => vec![*from, *to],
            Instruction::Between(Between { from, middle, to }) => vec![*from, *middle, *to],
        }
    }
}

pub fn part2(input: &str) -> String {
    let mut count = 0;
    let mut registry = HashMap::new();

    let instructions: Vec<_> = input
        .trim()
        .split("\n")
        .map(|line| Instruction::from_str(line, &mut registry, &mut count))
        .collect();

    let mut known_positions: HashMap<Id, Position> = HashMap::new();
    let mut id_instructions: HashMap<Id, Vec<Instruction>> = HashMap::new();
    let mut queue: VecDeque<Id> = VecDeque::new();

    for instruction in instructions {
        let i_clone = instruction.clone();
        let members = instruction.get_members();
        for member in members {
            id_instructions
                .entry(member)
                .and_modify(|v| v.push(i_clone.clone()))
                .or_insert_with(|| vec![i_clone.clone()]);
        }

        if let Instruction::At(At { name, position }) = instruction {
            queue.push_back(name);
            known_positions.insert(name, position);
        }
    }

    while let Some(current) = queue.pop_front() {
        for instruction in id_instructions.get(&current).unwrap() {
            let target = match instruction {
                Instruction::At(_) => None,
                Instruction::Delta(Delta { from, diff, to }) => {
                    match (known_positions.get(from), known_positions.get(to)) {
                        (None, None) => None,
                        (None, Some(to)) => Some((diff.reverse().apply_to(to), from)),
                        (Some(from), None) => Some((diff.apply_to(from), to)),
                        (Some(_), Some(_)) => None,
                    }
                }
                Instruction::Between(Between { from, middle, to }) => {
                    match (
                        known_positions.get(from),
                        known_positions.get(middle),
                        known_positions.get(to),
                    ) {
                        (None, None, None) => None,
                        (None, None, Some(_)) => None,
                        (None, Some(_), None) => None,
                        (None, Some(m), Some(t)) => Some((t.get_diff_to(m).apply_to(m), from)),
                        (Some(_), None, None) => None,
                        (Some(f), None, Some(t)) => Some((f.midpoint(t), middle)),
                        (Some(f), Some(m), None) => Some((f.get_diff_to(m).apply_to(m), to)),
                        (Some(_), Some(_), Some(_)) => None,
                    }
                }
            };

            if let Some((pos, ident)) = target {
                known_positions.insert(*ident, pos);
                queue.push_back(*ident);
            }
        }
    }

    let shovel = registry["SHOVEL"];
    let pos = known_positions[&shovel].clone();
    // registry
    //     .iter()
    //     .map(|(s, i)| (s, known_positions.get(i)))
    //     .for_each(|(s, p)| println!("{s}: {p:?}"));
    format!("{},{}", pos.x, pos.y)
    // "ciao".into()
}
