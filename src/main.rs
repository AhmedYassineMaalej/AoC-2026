use std::time::Instant;

#[allow(unused_imports)]
use problems::day03::{part1, part2};

mod problems;

fn main() {
    let input = include_str!("inputs/day03.txt");
    let start = Instant::now();

    let answer = part2(input);

    let duration = start.elapsed();

    println!("answer: {answer}");
    println!("duration: {duration:?}");
}
