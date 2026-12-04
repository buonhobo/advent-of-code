use std::io;

use crate::utils::*;

mod utils;
mod year2026;

fn main() -> io::Result<()> {
    let mut tester = Tester::new(2026, 4);
    tester.add_first_pair(
        "challenges/2026/04/inputs/official.txt",
        Some("challenges/2026/04/outputs/first/official.txt"),
    );
    tester.add_second_pair(
        "challenges/2026/04/inputs/official.txt",
        Some("challenges/2026/04/outputs/second/official.txt"),
    );
    tester.add_first_solution("check1", &year2026::day04::part1_check1);
    tester.add_first_solution("check2", &year2026::day04::part1_check2);
    tester.add_second_solution("check1", &year2026::day04::part2_check1);
    tester.add_second_solution("check2", &year2026::day04::part2_check2);

    let table = tabled::Table::new(tester.get_results()?);
    println!("{table}");

    Ok(())
}
