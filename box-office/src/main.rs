//! box-office: two halls, selling tickets, and moving a screening out of a closed hall.

use box_office::{emptiest, empty_hall, render, seat_group, transfer};

fn main() {
    let mut halls = vec![empty_hall(4, 6), empty_hall(5, 8)];

    for n in [3, 5, 2] {
        if let Some(blocks) = seat_group(&mut halls[0], n) {
            println!("hall 1, {n} people: {blocks:?}");
        }
    }
    print!("{}", render(&halls[0]));

    if let Some(hall) = emptiest(&halls) {
        println!("the hall with the most free seats has {} rows", hall.len());
    }

    println!("hall 1 is closing, moving everyone to hall 2");
    match transfer(&mut halls, 0, 1) {
        Some(blocks) => println!("new seats: {blocks:?}"),
        None => println!("not enough seats in hall 2"),
    }
    print!("{}", render(&halls[1]));
}
