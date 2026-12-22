//! Two RefCell borrows at once: it compiles, then panics when run.

use loyalty::shared::{Account, Card};

fn main() {
    let account = Account::open(1_000);
    let anna = Card::issue(&account, "Anna");
    let reading = account.borrow();
    println!("holders: {:?}", reading.holders());
    anna.spend(100);
    println!("balance: {}", reading.points);
}
