//! The same family without shared pointers: the account owns the data, a card is a number.

/// A card's number within the family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardId(usize);

/// A family: one account, a list of cardholders, and how many times each card was used.
#[derive(Debug, Default)]
pub struct Family {
    pub points: u64,
    holders: Vec<String>,
    uses: Vec<u32>,
}

impl Family {
    pub fn new(points: u64) -> Family {
        Family { points, ..Family::default() }
    }

    /// Issues a card and returns its number.
    pub fn issue(&mut self, holder: &str) -> CardId {
        self.holders.push(holder.to_string());
        self.uses.push(0);
        CardId(self.holders.len() - 1)
    }

    /// Spends points with a card. `false` if there aren't enough points.
    pub fn spend(&mut self, card: CardId, points: u64) -> bool {
        if self.points < points {
            return false;
        }
        self.points -= points;
        self.uses[card.0] += 1;
        true
    }

    pub fn holder(&self, card: CardId) -> &str {
        &self.holders[card.0]
    }

    pub fn uses(&self, card: CardId) -> u32 {
        self.uses[card.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_spends_from_one_account() {
        let mut family = Family::new(1_000);
        let anna = family.issue("Anna");
        let boris = family.issue("Boris");
        assert!(family.spend(anna, 300));
        assert!(!family.spend(boris, 800));
        assert_eq!(family.points, 700);
        assert_eq!((family.uses(anna), family.holder(boris)), (1, "Boris"));
    }
}
