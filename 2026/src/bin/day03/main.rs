use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("src/bin/day03/input_test_02.txt")?;

    // # are trees
    // . are land
    // and I don't wanna deal with just checking strings/chars
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|row| row.trim().chars().map(|plot| plot == '#').collect())
        .collect();

    let height = grid.len();
    let width = grid[0].len();
    println!("height: {}, width: {}", height, width);

    let mut squares: i32 = 0;
    for row in 0..height {
        for col in 0..width {
            let plot_has_tree = grid[row][col];
            if !plot_has_tree {
                continue;
            }

            println!("orig  x: {}, y: {}", col, row);
            for other_row in (row)..height {
                for other_col in (col)..width {
                    if row == other_row && col == other_col {
                        continue;
                    }

                    let other_plot_has_tree = grid[other_row][other_col];
                    println!("other x: {}. y: {}", other_col, other_row);
                    if !other_plot_has_tree {
                        continue;
                    }

                    if check_for_square(&grid, (row, col), (other_row, other_col)) {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("squares: {squares}");

    Ok(())
}

fn check_for_square(
    grid: &[Vec<bool>],
    top_left: (usize, usize),  // these are (row, col)
    top_right: (usize, usize), // these are (row, col)
) -> bool {
    let row_offset = top_right.0 - top_left.0;
    let col_offset = top_right.1 - top_left.1;

    // fail if we would go offgrid to the bottom left
    if col_offset > top_left.0 {
        return false;
    }

    let bot_left = (top_left.0 - col_offset, top_left.1 + row_offset);
    let bot_right = (bot_left.0 + row_offset, bot_left.1 + col_offset);

    // println!("topright x: {}. y: {}", top_right.1, top_right.0);
    // println!("botleft  x: {}. y: {}", bot_left.1, bot_left.0);
    // println!("botright x: {}. y: {}", bot_right.1, bot_right.0);

    let height = grid.len();
    let width = grid[0].len();

    if (bot_left.0 >= height || bot_left.1 >= width)
        || (bot_right.0 >= height || bot_right.1 >= width)
    {
        return false;
    }

    grid[bot_left.0][bot_left.1] && grid[bot_right.0][bot_right.1]
}
