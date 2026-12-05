use std::{fmt::Display, fs, io::Result, path::PathBuf, str::FromStr, time::Instant};

use tabled::Tabled;

#[derive(Clone, Copy)]
struct Challenge {
    year: u16,
    day: u8,
}

#[derive(Clone, Copy, Tabled)]
enum Part {
    First,
    Second,
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Part::First => "first",
            Part::Second => "second",
        };

        f.write_str(str)
    }
}

#[derive(Clone)]
struct Pair {
    input: PathBuf,
    output: Option<PathBuf>,
}

#[derive(Tabled)]
pub struct TestResult {
    year: u16,
    day: u8,
    part: Part,
    implementation_name: String,
    #[tabled(inline)]
    evaluation: Evaluation,
}

#[derive(Tabled)]
struct Evaluation {
    input_path: String,
    output_path: String,
    expected_output: String,
    actual_output: String,
    milliseconds: f32,
}

impl Pair {
    fn new<T>(base_path: PathBuf, input: T, output: Option<T>) -> Self
    where
        PathBuf: From<T>,
    {
        Self {
            input: base_path.join(PathBuf::from(input)),
            output: output.map(|p| base_path.join(PathBuf::from(p))),
        }
    }

    fn evaluate(&self, solution: Algo) -> Result<Evaluation> {
        let input_content = fs::read_to_string(&self.input)?;
        let start = Instant::now();
        let actual_output = solution(&input_content);
        let elapsed = start.elapsed();
        let milliseconds = elapsed.as_secs_f32() * 1000.0;
        let expected_output = self
            .output
            .clone()
            .and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_default();
        let output_path = self
            .output
            .clone()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let input_path = self.input.display().to_string();
        Ok(Evaluation {
            output_path,
            expected_output,
            actual_output,
            milliseconds,
            input_path,
        })
    }
}

type Algo = &'static dyn Fn(&str) -> String;
struct Solution {
    name: String,
    algo: Algo,
}
pub struct Tester {
    first_pairs: Vec<Pair>,
    first_solutions: Vec<Solution>,
    second_pairs: Vec<Pair>,
    second_solutions: Vec<Solution>,
    challenge: Challenge,
}

impl Tester {
    pub fn new(year: u16, day: u8) -> Self {
        Self {
            first_pairs: vec![],
            first_solutions: vec![],
            second_pairs: vec![],
            second_solutions: vec![],
            challenge: Challenge { year, day },
        }
    }

    fn get_base_path(&self) -> PathBuf {
        PathBuf::from_str(&format!(
            "challenges/{}/{:0>2}",
            self.challenge.year, self.challenge.day
        ))
        .expect("base path should exist")
    }

    pub fn add_first_pair<T>(&mut self, input: T, output: Option<T>)
    where
        PathBuf: From<T>,
    {
        self.first_pairs
            .push(Pair::new(self.get_base_path(), input, output));
    }
    pub fn add_second_pair<T>(&mut self, input: T, output: Option<T>)
    where
        PathBuf: From<T>,
    {
        self.second_pairs
            .push(Pair::new(self.get_base_path(), input, output));
    }

    pub fn add_first_solution(&mut self, name: &str, solution: Algo) {
        self.first_solutions.push(Solution {
            name: name.to_owned(),
            algo: solution,
        });
    }

    pub fn add_second_solution(&mut self, name: &str, solution: Algo) {
        self.second_solutions.push(Solution {
            name: name.to_owned(),
            algo: solution,
        });
    }

    fn test_batch(
        &self,
        pairs: &[Pair],
        solutions: &[Solution],
        part: Part,
    ) -> Result<Vec<TestResult>> {
        let mut results = vec![];

        for pair in pairs {
            for solution in solutions {
                let evaluation = pair.evaluate(solution.algo)?;
                let result = TestResult {
                    year: self.challenge.year,
                    day: self.challenge.day,
                    part,
                    implementation_name: solution.name.clone(),
                    evaluation,
                };
                results.push(result);
            }
        }

        Ok(results)
    }

    pub fn get_results(&self) -> Result<Vec<TestResult>> {
        let mut results = vec![];

        results.extend(self.test_batch(&self.first_pairs, &self.first_solutions, Part::First)?);
        results.extend(self.test_batch(
            &self.second_pairs,
            &self.second_solutions,
            Part::Second,
        )?);

        Ok(results)
    }
}
