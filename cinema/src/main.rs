//! cinema: seats a party in a hall and draws a seating chart.
//!
//! Usage: `cinema <how many people>`.

use std::env;
use std::process;

use cinema::{COLS, Hall, ROWS, seat_group, total_price};

const USAGE: &str = "usage: cinema <how many people>";

/// Prints a hint and ends the program. Control never comes back,
/// so the return type is `!`.
fn usage() -> ! {
    eprintln!("{USAGE}");
    process::exit(2);
}

/// The hall at the start of the screening: some of the tickets are already sold.
fn sold_so_far() -> Hall {
    let mut hall = [[false; COLS]; ROWS];
    for (row, col) in [(0, 3), (1, 1), (1, 2), (2, 3), (2, 4), (3, 0), (3, 7), (4, 5)] {
        hall[row][col] = true;
    }
    hall
}

/// The seating chart: `x` was sold earlier, `*` is our seats, `.` is free.
fn render(before: Hall, after: Hall) -> String {
    let mut out = String::from("   screen\n");
    for row in 0..ROWS {
        out.push_str(&format!("{} ", row + 1));
        for col in 0..COLS {
            let mark = if before[row][col] {
                'x'
            } else if after[row][col] {
                '*'
            } else {
                '.'
            };
            out.push(mark);
        }
        out.push('\n');
    }
    out
}

fn main() {
    let Some(arg) = env::args().nth(1) else { usage() };
    let n: usize = match arg.parse() {
        Ok(n) if n > 0 => n,
        _ => usage(),
    };

    let hall = sold_so_far();
    let Some((after, blocks)) = seat_group(hall, n) else {
        eprintln!("not enough seats for {n} people");
        process::exit(1);
    };

    print!("{}", render(hall, after));
    for (row, start, size) in &blocks {
        println!("row {}, seats {}–{}", row + 1, start + 1, start + size);
    }
    if let Some(total) = total_price(&blocks) {
        println!("total {} ₽ {:02} kopecks", total / 100, total % 100);
    }
}
