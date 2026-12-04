type Grid = Vec<Vec<bool>>;

#[allow(unused)]
pub fn part1(input: &str) -> i32 {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|pos| pos == '#').collect())
        .collect();

    let mut trees = Vec::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell {
                trees.push((i, j));
            }
        }
    }

    let mut total = 0;
    for (i, tree) in trees.iter().enumerate() {
        let squares = count_squares(*tree, &grid, &trees[i + 1..]);
        total += squares;
    }

    total
}

// count squares with position as its top left corner
fn count_squares((row, col): (usize, usize), grid: &Grid, trees: &[(usize, usize)]) -> i32 {
    let mut count = 0;

    for &(other_row, other_col) in trees {
        if other_row <= row || other_col <= col {
            continue;
        }

        if other_row - row != other_col - col {
            continue;
        }

        if grid[row][other_col] && grid[other_row][col] {
            count += 1;
        }
    }

    count
}

#[allow(unused)]
pub fn part2(input: &str) -> i32 {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|pos| pos == '#').collect())
        .collect();

    let mut trees = Vec::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell {
                trees.push((i, j));
            }
        }
    }

    let mut total = 0;
    for (i, tree) in trees.iter().enumerate() {
        let squares = count_squares_any(*tree, &grid, &trees[i + 1..]);
        total += squares;
    }

    total / 2
}

fn count_squares_any((row, col): (usize, usize), grid: &Grid, trees: &[(usize, usize)]) -> i32 {
    let mut count = 0;

    for &(other_row, other_col) in trees {
        let (corner3, corner4) = generate_corners(
            (row as i32, col as i32),
            (other_row as i32, other_col as i32),
        );

        if tree_at(corner3, grid) && tree_at(corner4, grid) {
            count += 1;
        }
    }

    count
}

fn generate_corners(
    (row, col): (i32, i32),
    (other_row, other_col): (i32, i32),
) -> ((i32, i32), (i32, i32)) {
    let side = (other_row - row, other_col - col);

    let rotated_side = (-side.1, side.0);

    let corner3 = (row + rotated_side.0, col + rotated_side.1);
    let corner4 = (other_row + rotated_side.0, other_col + rotated_side.1);

    (corner3, corner4)
}

fn tree_at((row, col): (i32, i32), grid: &Grid) -> bool {
    let rows = grid.len() as i32;
    let cols = grid[0].len() as i32;

    if row < 0 || row >= rows {
        return false;
    }

    if col < 0 || col >= cols {
        return false;
    }

    grid[row as usize][col as usize]
}

#[test]
fn test_generate_corner() {
    dbg!(generate_corners((3, 0), (4, 3)));
}
