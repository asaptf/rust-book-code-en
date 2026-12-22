//! word-freq: prints the most frequent words in a text file.
//!
//! Usage: `word-freq <file> [count]`, 10 words by default.

use std::env;
use std::fs;
use std::process::ExitCode;

use word_freq::{count_words, top_words};

const USAGE: &str = "usage: word-freq <file> [count]";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let Some(path) = args.next() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };

    let n = match args.next() {
        None => 10,
        Some(arg) => match arg.parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("'{arg}' is not a number\n{USAGE}");
                return ExitCode::FAILURE;
            }
        },
    };

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("could not read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };

    let counts = count_words(&text);
    for (word, count) in top_words(&counts, n) {
        println!("{count:>6}  {word}");
    }
    ExitCode::SUCCESS
}
