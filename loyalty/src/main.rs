//! loyalty: a promo, and a family account with Rc<RefCell> and with plain ownership.

use std::rc::Rc;

use loyalty::Promo;
use loyalty::owned::Family;
use loyalty::shared::{Account, Card};

fn main() {
    let promo = Promo::Both(Box::new(Promo::Percent(10)), Box::new(Promo::Off(5_000)));
    println!("ticket with the promo: {} ₽", promo.apply(40_000) / 100);

    println!("\nshared account:");
    let account = Account::open(1_000);
    let anna = Card::issue(&account, "Anna");
    let boris = Card::issue(&account, "Boris");
    println!("  owners of the account: {}", Rc::strong_count(&account));
    anna.spend(300);
    boris.spend(200);
    println!("  balance: {}, holders: {:?}", boris.balance(), account.borrow().holders());
    drop(boris);
    println!("  after Boris's card is lost: {:?}", account.borrow().holders());
    println!("  owners of the account: {}", Rc::strong_count(&account));

    println!("\nfamily without shared pointers:");
    let mut family = Family::new(1_000);
    let anna = family.issue("Anna");
    let boris = family.issue("Boris");
    family.spend(anna, 300);
    family.spend(boris, 200);
    println!(
        "  balance: {}, times {} spent points: {}",
        family.points,
        family.holder(anna),
        family.uses(anna)
    );
}
