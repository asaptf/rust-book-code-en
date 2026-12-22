//! Loop labels: the same seat search as `find_block`, only by brute force.
//!
//! To run it: `cargo run -p cinema --example labels`.

use cinema::{COLS, Hall, ROWS, find_block, row_order};

/// Go through all the starting seats and check `n` seats from each one.
/// Found a taken seat: drop this start and move on to the next.
fn find_with_continue(hall: Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 || n > COLS {
        return None;
    }
    for row in row_order(ROWS) {
        'start: for start in 0..=COLS - n {
            for taken in hall[row].into_iter().skip(start).take(n) {
                if taken {
                    continue 'start;
                }
            }
            return Some((row, start));
        }
    }
    None
}

/// The same without a separate function: a labeled block is an expression,
/// and `break 'search value` leaves all the loops at once.
fn main() {
    let mut hall = [[false; COLS]; ROWS];
    hall[2][3] = true;
    let n = 4;

    let found = 'search: {
        if n == 0 || n > COLS {
            break 'search None;
        }
        for row in row_order(ROWS) {
            'start: for start in 0..=COLS - n {
                for taken in hall[row].into_iter().skip(start).take(n) {
                    if taken {
                        continue 'start;
                    }
                }
                break 'search Some((row, start));
            }
        }
        None
    };

    println!("labeled block:    {found:?}");
    println!("continue 'start:  {:?}", find_with_continue(hall, n));
    println!("find_block:       {:?}", find_block(hall, n));
}
