use std::collections::HashMap;
use std::fs::read_to_string;

pub fn run() {
    let mut map = HashMap::<u64, u64>::new();

    for line in read_to_string("input.txt").unwrap().lines() {
        if let Ok(id) = line.trim().parse::<u64>() {
            map.insert(id, map.get(&id).unwrap_or(&0) + 1);
        } else {
            panic!("Invalid number: {line}");
        }
    }

    let mut arr: Vec<(&u64, &u64)> = map.iter().collect();
    arr.sort_by(|a, b| a.1.cmp(b.1));

    println!("{}", arr[0].0 * arr[1].0 * arr[2].0);
}