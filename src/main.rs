use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::fs::File;
use std::io::BufReader;
use std::io::BufRead;
use std::fs;
use std::path::Path;
use std::fmt::Write as _;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

fn main() -> io::Result<()> {
    // --- Start ---
    if !Path::new("wordlists").exists() {
        fs::create_dir_all("wordlists");
        print!("wordlists folder created");
    }

    print!("Enter SHA-256 Hash: ");

    // --- Hash input ---
    let mut input = String::new();

    io::stdout().flush().unwrap();
    io::stdin()                                 
        .read_line(&mut input)
        .expect("Input error");

    let search_hash = input.trim();
    

    // --- selecting list ---
    //goes through the lists one-by-one
    let mut found: bool = false;

    for entry in fs::read_dir("wordlists")? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }
        let list = File::open(&path)?;

        // defining Affixes
        const AFFIXES: &[&str] = &[
            "1","12","123","1234","123!","!","!!",".","*","#","?","2025","2026"
        ];

        let mut reader = BufReader::new(list);
        let mut buffer = String::new();
        let mut word = String::with_capacity(64);

        while reader.read_line(&mut buffer)? > 0{
            word.clear();
            word.push_str(buffer.trim_end());

            let word_len = word.len();

            //checks the word itself
            if hash(&word) == search_hash {
                println!("Hash found: {}", word);
                found = true;
                break;
            }
            
            //checks the word with suffix
            for suf in AFFIXES {
                word.truncate(word_len);
                word.push_str(suf);

                if hash(&word) == search_hash {
                    println!("Hash found: {}", word);
                    found = true;
                    break;
                }
            }

            if !found {
                //checks with prefix
                for pre in AFFIXES {
                    word.clear();
                    word.push_str(pre); 
                    word.push_str(buffer.trim_end());

                    if hash(&word) == search_hash {
                        println!("Hash found: {}", word);
                        found = true;
                        break;
                    }
                }

                if !found {
                    //checks with numbers 0-9999
                    word.clear();
                    word.push_str(buffer.trim_end());
                    for x in 0..9999 {
                        word.truncate(word_len);
                        write!(&mut word, "{}", x);

                        if hash(&word) == search_hash {
                            println!("Hash found: {}", word);
                            found = true;
                            break;
                        }
                    }

                }
            }

            buffer.clear();
        }

        if found {
            break;
        }
    }
    if !found {
        println!("Hash was not found");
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