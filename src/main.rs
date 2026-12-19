use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::fs::File;
use std::io::BufReader;
use std::io::BufRead;

fn main() -> io::Result<()> {
    // --- Start ---
    print!("Enter SHA-256 Hash: ");


    // --- Hash input ---
    let mut input = String::new();

    io::stdout().flush().unwrap();
    io::stdin()                                 
        .read_line(&mut input)
        .expect("Input error");

    let search_hash = input.trim();
    

    // --- Defining lists to search ---
    let file = File::open("wordlists/list1.txt")?;


    // --- Searching hash in lists ---
    let mut reader = BufReader::new(file);
    let mut buffer = String::new();

    while reader.read_line(&mut buffer)? > 0{
        let word = buffer.trim_end();

        if hash(word) == search_hash {
            println!("Hash found: {}", word);
            break;
        }

        buffer.clear();
    }

    Ok(())
}

fn hash(input: &str) -> String {
    /* imports needed:
        use sha2::{Digest, Sha256};
    */
    Sha256::digest(input.as_bytes())
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
    
}