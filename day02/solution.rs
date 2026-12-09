use std::error::Error;
use std::io::{self, BufRead};


fn main() -> Result<(), Box<dyn Error>> {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        println!("{line}");
    }

    Ok(())
}
