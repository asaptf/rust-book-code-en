//! seating: seats several groups in a small hall and draws a map of it.

use seating::{Hall, Seat, allocate};

fn main() {
    let mut hall = Hall::new(5, 10);
    for size in [4, 2, 3, 6, 8] {
        match allocate(&hall, size) {
            Some(block) => {
                let first = block[0];
                let last = block[block.len() - 1];
                println!(
                    "group of {size}: row {}, seats {}–{}",
                    first.row, first.number, last.number
                );
                for seat in block {
                    hall.take(seat);
                }
            }
            None => println!("group of {size}: no seats"),
        }
    }
    println!();
    for row in 1..=hall.rows() {
        let line: String = (1..=hall.seats_per_row())
            .map(|number| if hall.is_free(Seat { row, number }) { '·' } else { '■' })
            .collect();
        println!("row {row}  {line}");
    }
}
