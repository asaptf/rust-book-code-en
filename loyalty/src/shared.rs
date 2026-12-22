//! Cards that share one account: `Rc<RefCell<…>>` and `Weak`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// A family's shared bonus account.
#[derive(Debug, Default)]
pub struct Account {
    pub points: u64,
    /// The account's cards. `Weak`, so that neither side keeps the other alive forever.
    cards: Vec<Weak<Card>>,
}

impl Account {
    /// A new account, already in its shared wrapper.
    pub fn open(points: u64) -> Rc<RefCell<Account>> {
        Rc::new(RefCell::new(Account { points, cards: Vec::new() }))
    }

    /// Holders of the cards that still exist.
    pub fn holders(&self) -> Vec<String> {
        self.cards.iter().filter_map(Weak::upgrade).map(|card| card.holder.clone()).collect()
    }
}

/// A family member's card. Owns its holder's name and shares the account with other cards.
#[derive(Debug)]
pub struct Card {
    pub holder: String,
    account: Rc<RefCell<Account>>,
    uses: Cell<u32>,
}

impl Card {
    /// Issues a card and registers it with the account.
    pub fn issue(account: &Rc<RefCell<Account>>, holder: &str) -> Rc<Card> {
        let card = Rc::new(Card {
            holder: holder.to_string(),
            account: Rc::clone(account),
            uses: Cell::new(0),
        });
        account.borrow_mut().cards.push(Rc::downgrade(&card));
        card
    }

    /// Spends points from the shared account. `false` if there aren't enough points.
    pub fn spend(&self, points: u64) -> bool {
        let mut account = self.account.borrow_mut();
        if account.points < points {
            return false;
        }
        account.points -= points;
        self.uses.set(self.uses.get() + 1);
        true
    }

    /// The balance of the shared account.
    pub fn balance(&self) -> u64 {
        self.account.borrow().points
    }

    /// How many times points were spent with this card.
    pub fn uses(&self) -> u32 {
        self.uses.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_share_one_account() {
        let account = Account::open(1_000);
        let anna = Card::issue(&account, "Anna");
        let boris = Card::issue(&account, "Boris");
        assert!(anna.spend(300));
        assert!(!boris.spend(800));
        assert!(boris.spend(700));
        assert_eq!(anna.balance(), 0);
        assert_eq!((anna.uses(), boris.uses()), (1, 1));
        drop(boris);
        assert_eq!(account.borrow().holders(), ["Anna"]);
        assert_eq!(Rc::strong_count(&account), 2);
    }
}
