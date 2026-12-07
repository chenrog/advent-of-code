use std::collections::HashMap;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("src/bin/day01/input.txt")?;

    let ids: Vec<i32> = contents
        .lines()
        .map(str::parse::<i32>)
        .collect::<Result<Vec<i32>, _>>()?;

    let mut id_frequency: HashMap<i32, i32> = HashMap::new();

    // longform
    //
    // for id in ids {
    //     if id_frequency.contains_key(&id) {
    //         let frequency = id_frequency.get_mut(&id).unwrap();
    //         *frequency += 1;
    //     } else {
    //         id_frequency.insert(id, 1);
    //     }
    // }

    for id in ids {
        *id_frequency.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<(i32, i32)> = id_frequency.into_iter().collect();
    counts.sort_by_key(|(_, count)| *count);

    let most_frequent_mult: i32 = counts.iter().rev().take(3).map(|(id, _)| *id).product();
    println!("most frequent: {most_frequent_mult}");

    let least_frequent_mult: i32 = counts.iter().take(3).map(|(id, _)| *id).product();
    println!("least frequent: {least_frequent_mult}");

    Ok(())
}
