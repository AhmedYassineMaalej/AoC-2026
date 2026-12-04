#[derive(Debug)]
struct Barcode {
    colors: Vec<Color>,
}

impl Barcode {
    fn parse(line: &str) -> Self {
        Self {
            colors: line.chars().map(Color::parse).collect(),
        }
    }

    fn print_cost(&self) -> usize {
        for pattern_length in 1.. {
            if let Some(pattern) = self.construct_pattern(pattern_length) {
                return pattern.length();
            }
        }

        unreachable!()
    }

    fn length(&self) -> usize {
        self.colors.len()
    }

    fn construct_pattern(&self, len: usize) -> Option<Self> {
        let mut pattern = vec![Color::Any; len];

        for (idx, color) in self.colors.iter().enumerate() {
            if *color == Color::Any {
                continue;
            }

            if pattern[idx % len] == *color {
                continue;
            }

            if pattern[idx % len] != Color::Any {
                return None;
            }

            pattern[idx % len] = *color;
        }

        Some(Self { colors: pattern })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
enum Color {
    Red,
    Orange,
    Green,
    Yellow,
    Blue,
    Violet,
    Any,
}

impl Color {
    fn parse(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Any,
            _ => unreachable!(),
        }
    }
}

pub fn part1(input: &str) -> usize {
    let barcodes = input.lines().map(Barcode::parse);

    let mut total = 0;
    for barcode in barcodes {
        total += barcode.print_cost();
    }

    total
}

pub fn part2(input: &str) -> usize {
    let barcode = Barcode::parse(&input.replace('\n', ""));

    barcode.print_cost()
}

#[test]
fn test_construct_pattern() {
    let barcode = Barcode::parse("rgbrgbrgbr");

    dbg!(barcode.construct_pattern(3));
}
