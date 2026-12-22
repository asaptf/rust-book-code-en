//! till: a mixed receipt with two tickets, snacks, and a coupon.

use till::{Coupon, Money, Receipt, Snack, Ticket};

fn main() {
    let mut receipt = Receipt::default();
    receipt
        .add(Ticket { film: "Stalker".to_string(), price: Money::rubles(400) })
        .add(Ticket { film: "Stalker".to_string(), price: Money::rubles(340) })
        .add(Snack { name: "popcorn".to_string(), price: Money::rubles(260) })
        .add(Snack { name: "lemonade".to_string(), price: Money::rubles(150) })
        .add(Coupon { code: "CINEMA100".to_string(), discount: Money::rubles(100) });
    println!("{}", receipt.render());
}
