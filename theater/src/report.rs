//! The format of the report lines. Needed only inside the crate.

use crate::money::Money;

/// "Hall 1: 3 sold, revenue 1200,00 ₽".
pub(crate) fn line(hall: &str, sold: usize, revenue: Money) -> String {
    format!("{hall}: {sold} sold, revenue {revenue}")
}
