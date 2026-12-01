use std::io;

use crate::utils::{Section::*, *};

mod utils;
mod year2026;

const YEAR: u16 = 2026;
const DAY: u8 = 1;
type PART = SecondPart;
type Chlg = Challenge<YEAR, DAY, PART>;

fn main() -> io::Result<()> {
    let (check_res, time) = Chlg::load(Example)?.check();

    if check_res {
        println!("Example is correct\ntime: {time}ms",);
        let (part_sol, time) = Chlg::get_solution(Official)?;
        println!("Official: {part_sol}\ntime: {time}ms");
    } else {
        println!("Example is not correct...");
        println!(
            "Expected solution is:\n{}",
            Chlg::load_output(Example).expect("The example output should be present")
        );
        let (part_sol, _) = Chlg::get_solution(Example)?;
        println!("Your solution is: \n{part_sol}");
    }

    Ok(())
}
