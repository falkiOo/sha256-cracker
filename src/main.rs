use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::fs::File;
use std::fs;
use std::path::Path;
use std::fmt::Write as _;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

// defining Affixes
const AFFIXES: &[&str] = &[
    "1","12","123","1234","12345","321","123!","!","!!",".","*","#","?","2025","2026"
];

fn main() -> io::Result<()> {
    // --- Start ---

    //CPU-Usage limiter
    //Eco mode: 80% performance, start programm with flag --eco, -e
    let args: Vec<String> = std::env::args().collect();
    let cpu_eco = args.iter().any(|a| a == "--eco" || a == "-e");

    if cpu_eco {
        let available_threads = std::thread::available_parallelism()
            .map(|c| c.get())
            .unwrap_or(1);

        let new_threads = ((available_threads as f64 * 0.8).round() as usize).max(1);

        rayon::ThreadPoolBuilder::new()
            .num_threads(new_threads)
            .build_global()
            .expect("Changing number of threads failed");
    }

    //creates wordlists file if it doesnt exist
    if !Path::new("wordlists").exists() {
        fs::create_dir_all("wordlists");
        println!("wordlists folder created");
    }
    print!("Enter SHA-256 Hash: ");


    // --- Hash input ---
    let mut input = String::new();

    io::stdout().flush().unwrap();
    io::stdin()                                 
        .read_line(&mut input)
        .expect("Input error");

    let search_hash = input.trim().to_lowercase();
    
    
    let found = AtomicBool::new(false); 
    let start = Instant::now(); //timer


    // --- selecting list ---
    //goes through the lists one-by-one

    for entry in fs::read_dir("wordlists")? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        //getting the content of the list and putting it in a vec
        let content = fs::read_to_string(path)?;
        let words: Vec<&str> = content.lines().map(|line| line.trim_end()).collect();

        //words are getting split to every thread
        words.par_iter().for_each_init(

            ||String::with_capacity(64),
            
            //code that every thread runs
            |word, &base_word| {
                if found.load(Ordering::Relaxed) {
                    return;
                }
                
                word.clear();
                word.push_str(&base_word);

                let word_len = &base_word.len();

                //checks the word itself
                if hash(&word) == search_hash {
                    println!("Hash found: {} (in {:?}s)", word, start.elapsed());
                    found.store(true, Ordering::Relaxed);
                    return;
                }
                
                //checks the word with suffix
                for suf in AFFIXES {
                    word.truncate(*word_len);
                    word.push_str(suf);

                    if hash(&word) == search_hash {
                        println!("Hash found: {} (in {:?}s)", word, start.elapsed());
                        found.store(true, Ordering::Relaxed);
                        return;
                    }
                }

                if !found.load(Ordering::Relaxed) {
                    //checks with prefix
                    for pre in AFFIXES {
                        word.clear();
                        word.push_str(pre); 
                        word.push_str(&base_word);

                        if hash(&word) == search_hash {
                            println!("Hash found: {} (in {:?}s)", word, start.elapsed());
                            found.store(true, Ordering::Relaxed);
                            return;
                        }
                    }

                    if !found.load(Ordering::Relaxed) {
                        //checks with numbers 0-9999
                        word.clear();
                        word.push_str(&base_word);
                        for x in 0..=9999 {
                            word.truncate(*word_len);
                            write!(&mut *word, "{}", x);

                            if hash(&word) == search_hash {
                                println!("Hash found: {} (in {:?}s)", word, start.elapsed());
                                found.store(true, Ordering::Relaxed);
                                return;
                            }
                        }

                    } else {
                        return;
                    }
                } else {
                    return;
                }
            }
        );
        if found.load(Ordering::Relaxed) {
            break;
        }
    
    }
    if !found.load(Ordering::Relaxed) {
        println!("Hash was not found");
    }
    Ok(())
}

fn hash(input: &str) -> String {
    /* imports needed:
        use sha2::{Digest, Sha256};
    */
    let digest = Sha256::digest(input.as_bytes());
    hex::encode(digest)
    
}
