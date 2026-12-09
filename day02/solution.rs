use std::collections::HashMap;
use std::error::Error;
use std::io;

fn get_distance(start: char, end: char) -> u64 {
    match (start, end) {
        ('r', 'r') => 6,
        ('r', 'o') => 1,
        ('r', 'y') => 2,
        ('r', 'g') => 3,
        ('r', 'b') => 4,
        ('r', 'v') => 5,
        ('o', 'r') => 5,
        ('o', 'o') => 6,
        ('o', 'y') => 1,
        ('o', 'g') => 2,
        ('o', 'b') => 3,
        ('o', 'v') => 4,
        ('y', 'r') => 4,
        ('y', 'o') => 5,
        ('y', 'y') => 6,
        ('y', 'g') => 1,
        ('y', 'b') => 2,
        ('y', 'v') => 3,
        ('g', 'r') => 3,
        ('g', 'o') => 4,
        ('g', 'y') => 5,
        ('g', 'g') => 6,
        ('g', 'b') => 1,
        ('g', 'v') => 2,
        ('b', 'r') => 2,
        ('b', 'o') => 3,
        ('b', 'y') => 4,
        ('b', 'g') => 5,
        ('b', 'b') => 6,
        ('b', 'v') => 1,
        ('v', 'r') => 1,
        ('v', 'o') => 2,
        ('v', 'y') => 3,
        ('v', 'g') => 4,
        ('v', 'b') => 5,
        ('v', 'v') => 6,
        _ => 0,
    }
}

fn craft_longest_string(input: &str) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    
    let mut alphabet = String::new();
    for (&c, &_n) in &counts {
        alphabet.push(c); 
    }

    let mut crafted = String::with_capacity(input.len());

    let mut curr = alphabet.chars().next().unwrap();
    let l = alphabet.len();
    for _ in 0..l {
        alphabet.retain(|c| c != curr);
        let n = counts.get(&curr).unwrap();
        for _ in 0..*n {
            crafted.push(curr);
        }
        // Find the next char that will give the most steps
        let mut max = 'x';
        for c in alphabet.chars() {
            if get_distance(curr, c) > get_distance(curr, max) {
                max = c;
            }
        }
        curr = max;
    }
    crafted
}

fn walk_roygbv(input: &str) -> u64 {
    let mut steps: u64 = 0;
    let mut prev = 'r';
    for curr in input.chars() {
        steps += get_distance(prev, curr);
        prev = curr;
    }
    steps
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let line = line.trim();

    // Star 1
    let steps = walk_roygbv(line);
    println!("Walked {} steps", steps);

    // Star 2
    let line = craft_longest_string(&line);
    let steps = walk_roygbv(&line);
    println!("Longest string walked {steps}");

    Ok(())
}
