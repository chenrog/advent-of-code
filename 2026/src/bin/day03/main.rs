use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("src/bin/day03/input.txt")?;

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
    for (y_idx, row) in grid.iter().enumerate() {
        for (x_idx, tree) in row.iter().enumerate() {
            if !*tree {
                continue;
            }

            // check all future plots in this row for tree to check for squares
            // we would have top left and right and we should look at indices for bottom 2 coords
            let future_plots = &row[x_idx + 1..];
            for (idx_offset, other_tree) in future_plots.iter().enumerate() {
                if !*other_tree {
                    continue;
                }

                let other_x_idx = idx_offset + x_idx + 1;

                let distance = other_x_idx - x_idx;
                if (y_idx + distance < height)             // not out of bounds
                    && grid[y_idx + distance][x_idx]       // bottom left is tree
                    && grid[y_idx + distance][other_x_idx] // bottom right is tree
                {
                    squares += 1;
                }
            }
        }
    }

    println!("squares: {squares}");

    Ok(())
}
