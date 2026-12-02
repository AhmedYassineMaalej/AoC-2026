use std::time::Instant;

use crate::problems::day2::{part1, part2};

mod problems;

fn main() {
    let input = include_str!("inputs/day2.txt");
    let start = Instant::now();

    let answer = part1(input);

    let duration = start.elapsed();

    println!("answer: {answer}");
    println!("duration: {duration:?}");
}
