#[derive(Debug)]
struct Barcode<'a> {
    colors: &'a [u8],
}

impl<'a> Barcode<'a> {
    fn parse(line: &'a str) -> Self {
        Self {
            colors: line.as_bytes(),
        }
    }

    /// returns the minimum cost of printing this barcode
    /// this works by trying to find a pattern of length 1, 2 and so on
    fn print_cost(&self) -> usize {
        for pattern_length in 1.. {
            if self.has_pattern_of_length(pattern_length) {
                return pattern_length;
            }
        }

        unreachable!()
    }

    /// returns whether a pattern of length `len` can cover the barcode
    /// to test whether a pattern of length `n` can be constructed,
    /// the colors at `0`, `n`, `2n`, ... must be the same
    /// the colors at `1`, `n + 1`, `2n + 1`, ... must be the same
    /// the colors at `2`, `n + 2`, `2n + 2`, ... must be the same
    /// and so on.
    fn has_pattern_of_length(&self, len: usize) -> bool {
        for remainder in 0..len {
            let colors = self.get_colors(remainder, len);
            if !all_equal(colors) {
                return false;
            }
        }

        true
    }

    /// get all colors of this barcode of index equal to `start + k * step`
    fn get_colors(&self, start: usize, step: usize) -> impl Iterator<Item = &u8> {
        self.colors
            .iter()
            .skip(start)
            .step_by(step)
            .filter(|color| **color != b'?')
    }
}

fn all_equal<I>(mut iter: I) -> bool
where
    I: Iterator,
    I::Item: PartialEq,
{
    match iter.next() {
        Some(first) => iter.all(|x| x == first),
        None => true,
    }
}

#[allow(unused)]
pub fn part1(input: &str) -> usize {
    let barcodes = input.lines().map(Barcode::parse);

    let mut total = 0;
    for barcode in barcodes {
        total += barcode.print_cost();
    }

    total
}

#[allow(unused)]
pub fn part2(input: &str) -> usize {
    let binding = input.replace('\n', "");
    let barcode = Barcode::parse(&binding);

    barcode.print_cost()
}

#[test]
fn test_construct_pattern() {
    let barcode = Barcode::parse("rgbrgbrgbr");

    dbg!(barcode.has_pattern_of_length(3));
}
