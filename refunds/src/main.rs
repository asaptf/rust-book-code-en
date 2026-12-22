//! refunds: how much to refund for a ticket at different times before the screening.

use refunds::{Ticket, refund};

fn main() {
    let tickets = [
        ("regular", Ticket { price: 45_000, promo: false }),
        ("promo", Ticket { price: 30_001, promo: true }),
    ];
    let moments = [
        ("two days ahead", 2 * 24 * 60),
        ("five hours ahead", 5 * 60),
        ("an hour ahead", 60),
        ("after the start", -10),
    ];
    for (kind, ticket) in &tickets {
        println!("{kind} ticket, {}.{:02} ₽:", ticket.price / 100, ticket.price % 100);
        for (label, minutes) in moments {
            let back = refund(ticket, minutes);
            println!("  {label:<16} → {}.{:02} ₽", back / 100, back % 100);
        }
    }
}
