use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    part1()?;
    part2()
}

fn part1() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("src/bin/day04/input.txt")?;
    let barcodes: Vec<&str> = input.lines().collect();

    let mut count = 0;
    for barcode in barcodes {
        let max_len_possible = barcode.len();
        for size in 1..=max_len_possible {
            let mut matched: bool = true;
            let mut sub_barcode: Vec<char> = vec!['?'; size];

            for (idx, char) in barcode.chars().enumerate() {
                // char matches or is a wildcard (order for suboptimization)
                if char == '?' || char == sub_barcode[idx % size] {
                    continue;
                }
                // char is not wild and needs to override current sub_barcode
                else if char != '?' && sub_barcode[idx % size] == '?' {
                    sub_barcode[idx % size] = char;
                    continue;
                }

                // cannot override + no match
                matched = false;
                break;
            }

            if matched {
                count += size;
                break;
            }
        }
    }

    println!("part1 count: {count}");

    Ok(())
}

fn part2() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("src/bin/day04/input.txt")?;
    let barcode = input.replace("\n", "");

    let mut count = 0;
    let max_len_possible = barcode.len();
    for size in 1..=max_len_possible {
        let mut matched: bool = true;
        let mut sub_barcode: Vec<char> = vec!['?'; size];

        for (idx, char) in barcode.chars().enumerate() {
            // char matches or is a wildcard (order for suboptimization)
            if char == '?' || char == sub_barcode[idx % size] {
                continue;
            }
            // char is not wild and needs to override current sub_barcode
            else if char != '?' && sub_barcode[idx % size] == '?' {
                sub_barcode[idx % size] = char;
                continue;
            }

            // cannot override + no match
            matched = false;
            break;
        }

        if matched {
            count += size;
            break;
        }
    }

    println!("part2 count: {count}");

    Ok(())
}
