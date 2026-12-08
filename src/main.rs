use std::io;

use crate::utils::*;

mod utils;
mod year2026;

fn main() -> io::Result<()> {
    let mut tester = Tester::new(2026, 8);
    tester.add_first_pair("inputs/example.txt", Some("outputs/first/example.txt"));
    tester.add_first_pair("inputs/official.txt", Some("outputs/first/official.txt"));
    // tester.add_second_pair("inputs/example.txt", Some("outputs/second/example.txt"));
    // tester.add_second_pair("inputs/official.txt", Some("outputs/second/official.txt"));
    tester.add_first_solution("naive", &year2026::day08::part1);
    // tester.add_first_solution("naive", &year2026::day08::part2);

    let table = tabled::Table::new(tester.get_results()?);
    println!("{table}");

    Ok(())
}
