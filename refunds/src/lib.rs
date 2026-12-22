//! Ticket refunds. How much to give back depends on how many minutes before the
//! screening the customer shows up and on whether it's a promo ticket.
//!
//! ```
//! use refunds::{Ticket, refund};
//!
//! let ticket = Ticket { price: 45_000, promo: false };
//! assert_eq!(refund(&ticket, 2 * 24 * 60), 45_000);
//! ```

/// A day or more before the screening we refund everything.
pub const FULL_REFUND_MINUTES: i64 = 24 * 60;
/// Three hours or more before, we refund half.
pub const HALF_REFUND_MINUTES: i64 = 3 * 60;

/// A sold ticket. The price is in kopecks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub price: u64,
    pub promo: bool,
}

/// The refund in kopecks, rounded down.
///
/// `minutes_before` is how many minutes are left until the screening; after it starts,
/// the number is negative. A promo ticket is refunded by half at most.
///
/// ```
/// use refunds::{Ticket, refund};
///
/// let promo = Ticket { price: 30_001, promo: true };
/// assert_eq!(refund(&promo, 3 * 24 * 60), 15_000);
/// assert_eq!(refund(&promo, -5), 0);
/// ```
pub fn refund(ticket: &Ticket, minutes_before: i64) -> u64 {
    let mut percent = percent_for(minutes_before);
    if ticket.promo {
        percent = percent.min(50);
    }
    ticket.price * percent / 100
}

/// The refund percentage for the time left before the screening.
fn percent_for(minutes_before: i64) -> u64 {
    if minutes_before >= FULL_REFUND_MINUTES {
        100
    } else if minutes_before >= HALF_REFUND_MINUTES {
        50
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_changes_exactly_at_the_boundaries() {
        assert_eq!(percent_for(FULL_REFUND_MINUTES), 100);
        assert_eq!(percent_for(FULL_REFUND_MINUTES - 1), 50);
        assert_eq!(percent_for(HALF_REFUND_MINUTES), 50);
        assert_eq!(percent_for(HALF_REFUND_MINUTES - 1), 0);
    }

    #[test]
    fn nothing_after_the_start() {
        assert_eq!(percent_for(0), 0);
        assert_eq!(percent_for(-90), 0);
    }
}
