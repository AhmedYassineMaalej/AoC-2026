use std::collections::{HashMap, HashSet};

use fxhash::FxHashSet;

#[derive(Debug, Clone)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Instruction {
    fn parse(value: &str) -> Self {
        let len = value.len();

        debug_assert_eq!(&value[0..1], "[");
        debug_assert_eq!(&value[len - 2..len - 1], "]");

        let inner = &value[1..len - 1];

        if inner == "oct" {
            return Self::Octal;
        }

        if inner == "bksp" {
            return Self::Backspace;
        }

        if &inner[0..1] == "*" {
            return Self::Multiply(inner[1..].parse().unwrap());
        }

        if &inner[0..1] == "/" {
            return Self::Divide(inner[1..].parse().unwrap());
        }

        if let Some(arrow_idx) = inner.find("->") {
            let from = inner[..arrow_idx].parse().unwrap();
            let to = inner[arrow_idx + 2..].parse().unwrap();
            return Self::Replace(from, to);
        }

        Self::Append(inner.parse().unwrap())
    }
}

impl Instruction {
    fn calculate(&self, value: u32) -> u32 {
        match self {
            Instruction::Append(a) => value * 10 + a,
            Instruction::Multiply(a) => value * a,
            Instruction::Divide(a) => value / a,
            Instruction::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Instruction::Octal => format!("{value:o}").parse().unwrap(),
            Instruction::Backspace => value / 10,
        }
    }
}

#[allow(unused)]
pub fn part1(input: &str) -> u32 {
    let instructions: Vec<Instruction> = input.trim().split(' ').map(Instruction::parse).collect();

    let mut values = FxHashSet::default();
    values.insert(0);

    for _ in 0..3 {
        let mut next_values = FxHashSet::default();

        for value in values {
            for instruction in &instructions {
                next_values.insert(instruction.calculate(value));
            }
        }

        values = next_values;
    }

    values.iter().sum()
}

pub fn part2(input: &str) -> u32 {
    let instructions: Vec<Instruction> = input.trim().split(' ').map(Instruction::parse).collect();

    let mut values = FxHashSet::default();
    values.insert(0);

    let mut to_visit = Vec::new();
    to_visit.push(0);

    while !to_visit.is_empty() {
        let mut new_values = Vec::new();
        for value in to_visit.drain(..) {
            for instruction in &instructions {
                let new_value = instruction.calculate(value);
                if new_value <= 9999 {
                    new_values.push(new_value);
                }
            }
        }

        for new_value in new_values {
            if values.contains(&new_value) {
                continue;
            }

            values.insert(new_value);
            to_visit.push(new_value);
        }
    }

    values.iter().sum()
}
