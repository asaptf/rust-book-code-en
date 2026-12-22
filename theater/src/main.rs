//! theater: sells a few seats and prints the hall's report.

use theater::{Hall, Money};

fn main() {
    let mut hall = Hall::new("Hall 2", 3, 6, Money::rubles(450));
    for (row, seat) in [(2, 3), (2, 4), (2, 4), (4, 1), (3, 6)] {
        match hall.sell(row, seat) {
            Ok(price) => println!("row {row}, seat {seat}: {price}"),
            Err(error) => println!("row {row}, seat {seat}: {error}"),
        }
    }
    println!("{}", hall.summary());
}
