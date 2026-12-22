//! Money in kopecks.

use std::fmt;

/// An amount in kopecks. The field is private: `Money` can only be created through
/// its methods, so there are no fractional rubles and no negative amounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(u64);

impl Money {
    /// Zero rubles.
    pub const ZERO: Money = Money(0);

    /// A whole number of rubles.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// The sum of two amounts.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// The amount multiplied by the number of tickets.
    pub fn times(self, count: usize) -> Money {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        Money(self.0.saturating_mul(count))
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}
