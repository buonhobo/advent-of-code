use std::collections::{HashMap, HashSet};

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
enum Instruction {
    At(Position),
    From(Delta, String),
    Between(String, String),
    Outside(String, String),
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct Delta {
    dx: i32,
    dy: i32,
}

impl Position {
    fn from_str(coords: &str) -> Self {
        let (x, y) = coords.split_once(",").unwrap();
        Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    }

    fn apply_delta(&self, Delta { dx, dy }: &Delta) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }

    fn delta_to(&self, Position { x, y }: &Position) -> Delta {
        Delta {
            dx: self.x - x,
            dy: self.y - y,
        }
    }

    fn midpoint(&self, Position { x, y }: &Position) -> Position {
        Self {
            x: self.x.midpoint(*x),
            y: self.y.midpoint(*y),
        }
    }
}

impl Delta {
    fn apply_to(&self, position: &Position) -> Position {
        position.apply_delta(self)
    }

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
}

impl Instruction {
    fn solve(&self, instructions: &HashMap<String, Instruction>) -> Position {
        match self {
            Instruction::At(pos) => pos.clone(),
            Instruction::From(delta, from) => instructions
                .get(from)
                .unwrap()
                .solve(instructions)
                .apply_delta(delta),
            Instruction::Between(a, b) => {
                let b = instructions.get(b).unwrap().solve(instructions);
                let a = instructions.get(a).unwrap().solve(instructions);
                a.midpoint(&b)
            }
            Instruction::Outside(a, b) => {
                let a = instructions.get(a).unwrap().solve(instructions);
                let b = instructions.get(b).unwrap().solve(instructions);
                a.delta_to(&b).apply_to(&b)
            }
        }
    }

    fn named(&self, name: &str) -> NamedInstruction {
        NamedInstruction {
            name: name.to_owned(),
            instruction: self.clone(),
        }
    }

    fn solve2(
        &self,
        name: &str,
        instructions: &HashMap<String, Vec<Instruction>>,
        visited: &mut HashSet<NamedInstruction>,
    ) {
        let named = self.named(name);
        if visited.contains(&named) {
            return;
        }
        println!("{name}: {self:?}");
        visited.insert(named);
        match self {
            Instruction::At(pos) => {}
            Instruction::From(delta, from) => {
                instructions
                    .get(from)
                    .unwrap()
                    .iter()
                    .for_each(|i| i.solve2(from, instructions, visited));
            }
            Instruction::Between(a, b) => {
                let a = instructions
                    .get(a)
                    .unwrap()
                    .iter()
                    .for_each(|i| i.solve2(a, instructions, visited));
                let b = instructions
                    .get(b)
                    .unwrap()
                    .iter()
                    .for_each(|i| i.solve2(b, instructions, visited));
            }
            Instruction::Outside(a, b) => {
                let a = instructions
                    .get(a)
                    .unwrap()
                    .iter()
                    .for_each(|i| i.solve2(a, instructions, visited));
                let b = instructions
                    .get(b)
                    .unwrap()
                    .iter()
                    .for_each(|i| i.solve2(b, instructions, visited));
            }
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
struct NamedInstruction {
    name: String,
    instruction: Instruction,
}

pub fn part1(input: &str) -> String {
    let mut instructions: HashMap<String, Instruction> = HashMap::new();

    for line in input.trim().split("\n") {
        let mut tokens = line.split_whitespace();
        let name = tokens.next().unwrap().into();
        let _is = tokens.next();
        match tokens.next().unwrap() {
            "at" => {
                let coords = tokens.next().unwrap();
                let instruction = Instruction::At(Position::from_str(coords));
                instructions.insert(name, instruction);
            }
            "between" => {
                let first = tokens.next().unwrap().to_owned();
                let _and = tokens.next().unwrap();
                let second = tokens.next().unwrap().to_owned();
                let instruction = Instruction::Between(first, second);
                instructions.insert(name, instruction);
            }
            delta => {
                let _from = tokens.next().unwrap();
                let point = tokens.next().unwrap().to_owned();
                let delta = Delta::from_str(delta);
                let instruction = Instruction::From(delta, point);
                instructions.insert(name, instruction);
            }
        };
    }

    let shovel = instructions.get("SHOVEL").unwrap().solve(&instructions);

    format!("{},{}", shovel.x, shovel.y)
}

pub fn part2(input: &str) -> String {
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in input.trim().split("\n") {
        let mut tokens = line.split_whitespace();
        let name = tokens.next().unwrap().into();
        let _is = tokens.next();
        match tokens.next().unwrap() {
            "at" => {
                let coords = tokens.next().unwrap();
                let instruction = Instruction::At(Position::from_str(coords));
                instructions
                    .entry(name)
                    .and_modify(|v| v.push(instruction.clone()))
                    .or_insert(vec![instruction]);
            }
            "between" => {
                let first = tokens.next().unwrap().to_owned();
                let _and = tokens.next().unwrap();
                let second = tokens.next().unwrap().to_owned();

                let instruction = Instruction::Between(first.clone(), second.clone());
                instructions
                    .entry(name.clone())
                    .and_modify(|v| v.push(instruction.clone()))
                    .or_insert(vec![instruction]);

                let instruction = Instruction::Outside(first.clone(), name.clone());
                instructions
                    .entry(second.clone())
                    .and_modify(|v| v.push(instruction.clone()))
                    .or_insert(vec![instruction]);

                let instruction = Instruction::Outside(second, name);
                instructions
                    .entry(first.clone())
                    .and_modify(|v| v.push(instruction.clone()))
                    .or_insert(vec![instruction]);
            }
            delta => {
                let _from = tokens.next().unwrap();
                let point = tokens.next().unwrap().to_owned();
                let delta = Delta::from_str(delta);

                let instruction = Instruction::From(delta.clone(), point.clone());
                instructions
                    .entry(name.clone())
                    .and_modify(|v| v.push(instruction.clone()))
                    .or_insert(vec![instruction]);

                let instruction = Instruction::From(delta.reverse(), name);
                instructions
                    .entry(point)
                    .and_modify(|v| v.push(instruction.clone()))
                    .or_insert(vec![instruction]);
            }
        };
    }

    let mut visited = HashSet::new();
    let shovel = instructions.get("X").unwrap()[0].solve2("X", &instructions, &mut visited);

    format!("ciao")
}
