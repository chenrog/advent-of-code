use std::collections::HashMap;
use std::error::Error;
use std::{array, fs};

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

    let mut most_frequent_ids: [(i32, i32); 3] = [(0, 0); 3];
    for (id, frequency) in id_frequency {
        if frequency > most_frequent_ids[0].1 {
            most_frequent_ids[2] = most_frequent_ids[1];
            most_frequent_ids[1] = most_frequent_ids[0];
            most_frequent_ids[0] = (id, frequency);
        } else if frequency > most_frequent_ids[1].1 {
            most_frequent_ids[2] = most_frequent_ids[1];
            most_frequent_ids[1] = (id, frequency);
        } else if frequency > most_frequent_ids[2].1 {
            most_frequent_ids[2] = (id, frequency);
        }
    }

    let result = most_frequent_ids
        .iter()
        .fold(1, |product, id_frequency| product * id_frequency.0);

    print!("{result}");

    Ok(())
}
