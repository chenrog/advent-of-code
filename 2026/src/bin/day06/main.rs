use std::collections::HashMap;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let mut connections: HashMap<i32, Vec<i32>> = HashMap::new();

    let contents = fs::read_to_string("src/bin/day06/input.txt")?;
    for line in contents.lines() {
        // "1-2,3" -> ["1", "2", "3"]
        // first is connecting to all others (and vice versa)
        let parsed_line: Vec<&str> = line.split(['-', ',']).collect();
        let left: i32 = parsed_line[0].parse::<i32>()?;
        for node in &parsed_line[1..] {
            let right: i32 = node.parse::<i32>()?;
            connections.entry(left).or_default().push(right);
            connections.entry(right).or_default().push(left);
        }
    }

    // find a random corner
    let mut starting_corner: i32 = 0;
    for conn in &connections {
        if conn.1.len() == 2 {
            starting_corner = *conn.0;
            break;
        }
    }

    let steps = (connections.len() as f64).sqrt();

    let center = step1(starting_corner, -1, -1, steps as i32, &connections);

    // for conn in connections {
    //     println!("{}: {} connections", conn.0, conn.1.len());
    // }

    println!("center: {}", center);

    Ok(())
}

// look for 2 nodes that were NOT the just visited ones
// starting prev1 and prev2 are 0 because node is in the corner
//
// goes "steps" times until we believe we're in the center
// though that can never happen in step1?
fn step1(
    node: i32,
    prev1: i32,
    prev2: i32,
    steps_left: i32,
    connections: &HashMap<i32, Vec<i32>>,
) -> i32 {
    let mut nodes_to_check: Vec<i32> = Vec::new();

    if let Some(candidate_nodes) = connections.get(&node) {
        for &candidate in candidate_nodes {
            if candidate != prev1 && candidate != prev2 {
                nodes_to_check.push(candidate);
            }
        }
    }

    step2(
        nodes_to_check[0],
        nodes_to_check[1],
        node,
        steps_left - 1,
        connections,
    )
}

// look for node shared by node1 and node2 that ISNT prev
//
// goes "steps" times until we believe we're in the center
fn step2(
    node1: i32,
    node2: i32,
    prev: i32,
    steps_left: i32,
    connections: &HashMap<i32, Vec<i32>>,
) -> i32 {
    if steps_left == 0 {
        return prev;
    }

    let Some(candidate_nodes_1) = connections.get(&node1) else {
        return -1;
    };

    let Some(candidate_nodes_2) = connections.get(&node2) else {
        return -1;
    };

    for candidate in candidate_nodes_1 {
        if candidate_nodes_2.contains(candidate) && *candidate != prev {
            return step1(*candidate, node1, node2, steps_left - 1, connections);
        }
    }

    // this should never hit, this is an ERROR
    -1
}
