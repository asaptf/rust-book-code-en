//! showtime: a screening, ticket sales with discounts, and the revenue.

use showtime::{Hall, Money, Show};

fn main() {
    let Some(mut show) = Show::builder("Stalker")
        .time("19:30")
        .hall(Hall::new("Hall 2", 5, 8))
        .price(Money::rubles(350))
        .build()
    else {
        eprintln!("the show wasn't built: it needs a hall and a price");
        return;
    };
    println!("{}", show.summary());

    for (row, col, percent, who) in [(2, 3, 0, "adult"), (2, 4, 15, "student"), (2, 4, 0, "adult")]
    {
        match show.sell(row, col, percent) {
            Some(paid) => println!("row {}, seat {}: {who}, {paid}", row + 1, col + 1),
            None => println!("row {}, seat {}: taken", row + 1, col + 1),
        }
    }
    println!("{} seats free, revenue {}", show.hall().free_seats(), show.revenue());
}
