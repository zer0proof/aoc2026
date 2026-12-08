use std::error::Error;
use std::io::{self, BufRead};
use std::collections::HashMap;

fn get_most_common(counts: &HashMap<u32, u64>) -> (u32, u32, u32) {
    let (mut first, mut second, mut third): (u32, u32, u32) = (0, 0, 0);
    for (key, value) in counts.iter() {
        if first == 0 {
            first = *key;
            second = *key;
            third = *key;
        }
        if *value < counts[&third] {
            continue;
        } else if *value > counts[&first] {
            third = second;
            second = first;
            first = *key; 
        } else if *value > counts[&second] {
            third = second;
            second = *key;
        } else {
            third = *key;
        }
    }

    (first, second, third)
}

fn get_least_common(counts: &HashMap<u32, u64>) -> (u32, u32, u32) {
    let (mut first, mut second, mut third): (u32, u32, u32) = (0, 0, 0);
    for (key, value) in counts.iter() {
        if first == 0 {
            first = *key;
            second = *key;
            third = *key;
        }
        if *value > counts[&third] {
            continue;
        } else if *value < counts[&first] {
            third = second;
            second = first;
            first = *key; 
        } else if *value < counts[&second] {
            third = second;
            second = *key;
        } else {
            third = *key;
        }
    }

    (first, second, third)
}


fn main() -> Result<(), Box<dyn Error>> {
    let mut counts: HashMap<u32, u64> = HashMap::new();
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        let n: u32 = line.trim().parse()?;
        let old_count = counts.get(&n).copied().unwrap_or(0);
        counts.insert(n, old_count + 1);
    }


    // First star -- 3 most common
    let (first, second, third) = get_most_common(&mut counts);
    let result: u64 = (first * second * third).into();
    println!("First star result: {result}");
    
    // Second star -- 3 least common
    let (first, second, third) = get_least_common(&mut counts);
    let result: u64 = (first * second * third).into();
    println!("Second star result: {result}");

    Ok(())
}
