use std::collections::HashMap;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let lines = read_lines("input.txt");
    let mut map: HashMap<i32, i32> = HashMap::new();

    for line in lines.iter() {
        let num: i32 = line.parse().unwrap();

        *map.entry(num).or_insert(0) += 1;
    }

    let mut records: Vec<_> = map.iter().collect();

    records.sort_unstable_by_key(|r| r.1);

    let len = records.len();

    let lowest = records[0].0 * records[1].0 * records[2].0;
    let highest = records[len - 1].0 * records[len - 2].0 * records[len - 3].0;

    println!("The product of the 3 lowest IDs is: {}", lowest);
    println!("The product of the 3 highest IDs is: {}", highest);

    Ok(())
}

fn read_lines(filename: &str) -> Vec<String> {
    let mut result = Vec::new();

    for line in fs::read_to_string(filename).unwrap().lines() {
        result.push(line.to_string())
    }

    result
}
