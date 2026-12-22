//! `process::exit` doesn't call `Drop`, and the buffer never gets written.
//!
//! To run it: `cargo run -p multiplex --example exit_buffer -- <file> [exit]`.

use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::{self, ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: exit_buffer <file> [exit]");
        return ExitCode::FAILURE;
    };
    let exit_early = args.next().as_deref() == Some("exit");

    let file = match File::create(&path) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("couldn't create {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut out = BufWriter::new(file);
    for row in 1..=5 {
        if let Err(err) = writeln!(out, "row {row}: sold") {
            eprintln!("write error: {err}");
            return ExitCode::FAILURE;
        }
    }

    if exit_early {
        process::exit(0); // `out` won't get its Drop called
    }
    ExitCode::SUCCESS // `out` will go out of scope and write out the rest of the buffer
}
