use std::collections::HashMap;
use std::error::Error;
use std::fs;

// string order:
// r o y g b v
fn main() -> Result<(), Box<dyn Error>> {
    let path = fs::read_to_string("src/bin/day02/input.txt")?;

    let waypoint_lookup = HashMap::from([
        (
            'r',
            HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]),
        ),
        (
            'o',
            HashMap::from([('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)]),
        ),
        (
            'y',
            HashMap::from([('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)]),
        ),
        (
            'g',
            HashMap::from([('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)]),
        ),
        (
            'b',
            HashMap::from([('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ]);

    let mut current_color = 'r';
    let mut total_steps = 0;
    let mut waypoint_counts =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

    for char in path.trim().chars() {
        *waypoint_counts.entry(char).or_insert(0) += 1;
        let steps = waypoint_lookup[&current_color][&char];
        total_steps += steps;
        current_color = char;
    }

    println!("steps: {total_steps}");

    // max steps
    let mut max_steps: i32 = 0;
    max_steps += waypoint_counts[&'r'] * 6;
    max_steps += (waypoint_counts[&'v'] * 6) - 1;
    max_steps += (waypoint_counts[&'b'] * 6) - 1;
    max_steps += (waypoint_counts[&'g'] * 6) - 1;
    max_steps += (waypoint_counts[&'y'] * 6) - 1;
    max_steps += (waypoint_counts[&'o'] * 6) - 1;

    println!("max possible steps: {max_steps}");

    Ok(())
}
