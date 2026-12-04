use std::time::Instant;

use crate::problems::day4::part2;

mod problems;

fn main() {
    let input = include_str!("inputs/day4.txt");
    let start = Instant::now();

    let answer = part2(input);

    let duration = start.elapsed();

    println!("answer: {answer}");
    println!("duration: {duration:?}");
}
