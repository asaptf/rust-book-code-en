//! bookings: the day's program, bookings, and a waiting list.

use bookings::{Bookings, Schedule, Seat, Time};

fn main() {
    let mut day = Schedule::default();
    day.add(Time::at(21, 45), "Solaris");
    day.add(Time::at(12, 0), "Mirror");
    day.add(Time::at(19, 30), "Stalker");
    day.add(Time::at(16, 15), "Andrei Rublev");

    let now = Time::at(17, 0);
    println!("after {now}:");
    for (time, title) in day.from(now) {
        println!("  {time} \"{title}\"");
    }

    let mut hall = Bookings::default();
    let requests = [
        ("Anna", Seat { row: 5, number: 7 }),
        ("Anna", Seat { row: 5, number: 8 }),
        ("Boris", Seat { row: 5, number: 8 }),
        ("Vera", Seat { row: 2, number: 1 }),
    ];
    for (name, seat) in requests {
        if let Err(error) = hall.book(name, seat) {
            println!("{name}: {error}, adding to the waiting list");
            hall.wait(name);
        }
    }
    for (name, seat) in hall.cancel("Anna") {
        println!("Anna canceled, seat {seat} goes to {name}");
    }
    for (name, count) in hall.report() {
        println!("{name}: {count} seat(s)");
    }
}
