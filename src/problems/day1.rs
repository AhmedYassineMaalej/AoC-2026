use std::cmp::Reverse;

#[allow(unused)]
pub fn part1(input: &str) -> usize {
    let mut ids = vec![0; 1000];

    input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .for_each(|id: usize| {
            ids[id] += 1;
        });

    let mut ids_freq: Vec<(usize, usize)> = ids
        .into_iter()
        .enumerate()
        .filter(|(_idx, part)| *part != 0)
        .collect();

    let (top_three, _, _) = ids_freq.select_nth_unstable_by_key(3, |pair| Reverse(pair.1));
    top_three.sort_unstable_by_key(|pair| Reverse(pair.1));

    top_three.iter().map(|pair| pair.0).product()
}

#[allow(unused)]
pub fn part2(input: &str) -> usize {
    let mut ids = vec![0; 1000];

    input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .for_each(|id: usize| {
            ids[id] += 1;
        });

    let mut ids_freq: Vec<(usize, usize)> = ids
        .into_iter()
        .enumerate()
        .filter(|(_idx, part)| *part != 0)
        .collect();

    let (top_three, _, _) = ids_freq.select_nth_unstable_by_key(3, |pair| pair.1);
    top_three.sort_unstable_by_key(|pair| pair.1);

    top_three.iter().map(|pair| pair.0).product()
}
