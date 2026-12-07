use std::collections::HashMap;

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
enum Instruction {
    At(Position),
    From(Delta, String),
    Between(String, String),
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

    fn midpoint(&self, Position { x, y }: &Position) -> Position {
        Self {
            x: self.x.midpoint(*x),
            y: self.y.midpoint(*y),
        }
    }
}

impl Delta {
    fn from_str(coords: &str) -> Self {
        let (x, y) = coords.split_once(",").unwrap();
        Self {
            dx: x.parse().unwrap(),
            dy: y.parse().unwrap(),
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
        }
    }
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
