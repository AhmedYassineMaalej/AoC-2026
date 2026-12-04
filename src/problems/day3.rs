type Grid = Vec<Vec<bool>>;

pub fn part1(input: &str) -> i32 {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|pos| pos == '#').collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut total = 0;
    for row in 0..rows {
        for col in 0..cols {
            if !grid[row][col] {
                continue;
            }

            let squares = count_squares((row, col), &grid);
            total += squares;
        }
    }

    total
}

// count squares with position as its top left corner
fn count_squares((row, col): (usize, usize), grid: &Grid) -> i32 {
    let mut other_row = row + 1;
    let mut other_col = col + 1;

    let mut count = 0;

    while other_col < grid[0].len() && other_row < grid.len() {
        if grid[row][other_col] && grid[other_row][col] && grid[other_row][other_col] {
            count += 1;
        }

        other_row += 1;
        other_col += 1;
    }

    count
}

pub fn part2(input: &str) -> i32 {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|pos| pos == '#').collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut total = 0;
    for row in 0..rows {
        for col in 0..cols {
            if !grid[row][col] {
                continue;
            }

            let squares = count_squares_any((row, col), &grid);
            total += squares;
        }
    }

    total / 4
}

fn count_squares_any((row, col): (usize, usize), grid: &Grid) -> i32 {
    let mut count = 0;

    let rows = grid.len();
    let cols = grid[0].len();

    for other_row in 0..rows {
        for other_col in 0..cols {
            if other_row == row && other_col == col {
                continue;
            }

            if !grid[other_row][other_col] {
                continue;
            }

            let (corner3, corner4) = generate_corners(
                (row as i32, col as i32),
                (other_row as i32, other_col as i32),
            );

            if tree_at(corner3, grid) && tree_at(corner4, grid) {
                count += 1;
            }
        }
    }

    count
}

fn generate_corners(
    (row, col): (i32, i32),
    (other_row, other_col): (i32, i32),
) -> ((i32, i32), (i32, i32)) {
    let side = (other_row as i32 - row as i32, other_col as i32 - col as i32);

    let rotated_side = (-side.1, side.0);

    let corner3 = (row as i32 + rotated_side.0, col as i32 + rotated_side.1);
    let corner4 = (
        other_row as i32 + rotated_side.0,
        other_col as i32 + rotated_side.1,
    );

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
