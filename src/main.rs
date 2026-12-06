use std::io;

use crate::utils::*;

mod utils;
mod year2026;

fn main() -> io::Result<()> {
    let mut tester = Tester::new(2026, 6);
    tester.add_first_pair("inputs/example.txt", Some("outputs/first/example.txt"));
    tester.add_first_pair("inputs/official.txt", Some("outputs/first/official.txt"));
    // tester.add_second_pair("inputs/example.txt", Some("outputs/second/example.txt"));
    // tester.add_second_pair("inputs/official.txt", Some("outputs/second/official.txt"));
    tester.add_first_solution("naive", &year2026::day06::part1);
    // tester.add_first_solution("opt", &year2026::day05::part1_bis);
    // tester.add_first_solution("iter", &year2026::day05::part1_iter);
    // tester.add_second_solution("naive", &year2026::day05::part2);
    // tester.add_second_solution("iter", &year2026::day05::part2_iter);

    let table = tabled::Table::new(tester.get_results()?);
    println!("{table}");

    Ok(())
}
