//! tickets: selling different kinds of tickets for one row.

use tickets::{Money, Row, Seat, Ticket};

fn main() {
    let base = Money::rubles(400);
    let mut row = Row::new(8);

    row.reserve(2, "Ivanova");
    let sales = [
        (3, Ticket::Adult),
        (4, Ticket::Student),
        (5, Ticket::Child { age: 4 }),
        (6, Ticket::Child { age: 9 }),
        (2, Ticket::Adult),
        (3, Ticket::Invitation),
    ];
    for (i, ticket) in sales {
        let document = if ticket.needs_document() { ", ID" } else { "" };
        match row.sell(i, ticket, base) {
            Some(paid) => println!("seat {}: {}{document}, {paid}", i + 1, ticket.label()),
            None => println!("seat {}: already sold", i + 1),
        }
    }
    println!("{}", row.render());

    if let Some(Seat::Sold { ticket, paid }) = row.seat(4) {
        println!("seat 5 sold: {ticket:?} for {paid}");
    }
    let refund = row.cancel(4).unwrap_or(Money::ZERO);
    println!("refund for seat 5: {refund}");
    println!("{}  revenue {}", row.render(), row.revenue());
}
