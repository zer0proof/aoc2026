use std::error::Error;
use std::io::{self, BufRead};

fn get_square_count(bitmap: &Vec<Vec<bool>>) -> u32 {
    let mut count = 0; 
    for i in 0..bitmap.len()-1 {
        for j in 0..bitmap[0].len()-1 {
            if !bitmap[i][j] {
                continue;
            }
            let distance_min = bitmap.len() - i.max(j);
            for k in 1..distance_min {
                if bitmap[i][j+k] && bitmap[i+k][j] && bitmap[i+k][j+k] {
                    count += 1;
                } 
            }
        }
    }

    count
}

fn get_diagonal_square_count(bitmap: &Vec<Vec<bool>>) -> u32 {
    let mut count = 0; 
    for i in 0..bitmap.len()-1 {
        for j in 0..bitmap[0].len()-1 {
            if !bitmap[i][j] {
                continue;
            }
            // (i + delta_i, j + delta_j) will be the coordinates
            // of the top right of the square. (i, j) is the top left
            for delta_i in 1..bitmap.len()-i {
                for delta_j in 0..bitmap.len()-j {
                    // It gets a little messy here and somethings could be combined...
                    // but alas. Just bounds checking here
                    if i + delta_i >= bitmap.len() || j + delta_j >= bitmap.len() {
                        continue;
                    }
                    if i < delta_j {
                        continue;
                    }
                    if j + delta_i >= bitmap.len() {
                        continue;
                    }
                    if i + delta_i < delta_j {
                        continue;
                    }
                    if i + delta_i >= bitmap.len() + delta_j {
                        continue;
                    }
                    if j + delta_j + delta_i >= bitmap.len() {
                        continue;
                    }
                    // Check top right, bottom right, bottom left (in this order)
                    if !bitmap[i+delta_i][j+delta_j] {
                        continue;
                    }
                    if !bitmap[i+delta_i-delta_j][j+delta_i+delta_j] {
                        continue;
                    }
                    if !bitmap[i-delta_j][j+delta_i] {
                        continue;
                    }
                    count += 1;
                }
            }
        }
    }

    count
}

// Assume that we are given a square (N x N)
// and let . represent 0 and # represent 1
fn main() -> Result<(), Box<dyn Error>> {
    let stdin = io::stdin();
    let mut map: Vec<Vec<bool>> = vec![];
    for line in stdin.lock().lines() {
        let line = line?;
        let line_bits: Vec<bool> = line.trim().chars().map(|c| c == '#').collect();
        map.push(line_bits);
    }

    // First star
    let count = get_square_count(&map);
    println!("There were {count} squares");

    // Second star
    let count = get_diagonal_square_count(&map);
    println!("There were {count} squares");


    Ok(())
}

