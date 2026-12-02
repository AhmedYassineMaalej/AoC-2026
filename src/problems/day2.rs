use std::cmp::Reverse;

fn index_of(waypoint: char) -> i32 {
    match waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(start: char, target: char) -> i32 {
    (index_of(target) - index_of(start) - 1).rem_euclid(6) + 1
}

#[test]
fn test_distance() {
    assert_eq!(distance('r', 'r'), 6);
    assert_eq!(distance('r', 'o'), 1);
    assert_eq!(distance('o', 'b'), 3);
}

#[allow(unused)]
pub fn part1(input: &str) -> i32 {
    let mut start = 'r';
    let mut total = 0;

    for target in input.trim().chars() {
        total += distance(start, target);
        start = target;
    }

    total
}

#[allow(unused)]
pub fn part2(input: &str) -> i32 {
    let mut counts = [0; 6];

    for waypoint in input.trim().chars() {
        counts[index_of(waypoint) as usize] += 1;
    }

    let mut start: i32 = 0;
    let mut total = 0;
    for target in [0, 5, 4, 3, 2, 1] {
        if counts[target as usize] == 0 {
            continue;
        }

        // if there are n 'o' waypoints
        // go from r to o once, then from o to o (n-1) times
        total += ((target - start - 1).rem_euclid(6) + 1) + (counts[target as usize] - 1) * 6;
        start = target;
    }

    total
}
