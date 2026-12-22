//! Seat categories in a hall and their prices.
//!
//! The box office, the website, and the mobile app depend on this crate: everything visible
//! from outside is public API and changes only by the rules of SemVer.

use std::fmt;
use std::str::FromStr;

/// A seat category.
///
/// Since 0.4.0 the enum is `#[non_exhaustive]`: the next category won't break those who
/// depend on the crate, but their `match` needs a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SeatKind {
    /// A standard seat.
    Standard,
    /// A seat with extra comfort.
    Vip,
    /// A place for a viewer in a wheelchair.
    Wheelchair,
    /// A sofa for two. One letter on the seating chart, the price of two standard seats.
    Sofa,
}

/// A price in kopecks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Price(pub u64);

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// The rate for a screening: the price of a standard seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tariff {
    /// The price of a standard seat.
    pub standard: Price,
}

impl Tariff {
    /// The price of a seat in this category at this rate.
    ///
    /// ```
    /// use seatclass::{Price, SeatKind, Tariff};
    /// let t = Tariff { standard: Price(40000) };
    /// assert_eq!(t.price(SeatKind::Vip), Price(60000));
    /// ```
    pub fn price(&self, kind: SeatKind) -> Price {
        match kind {
            SeatKind::Standard | SeatKind::Wheelchair => self.standard,
            SeatKind::Vip => Price(self.standard.0 * 3 / 2),
            SeatKind::Sofa => Price(self.standard.0 * 2),
        }
    }
}

/// An error parsing a category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownKind(pub char);

impl fmt::Display for UnknownKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown seat category: {:?}", self.0)
    }
}

impl std::error::Error for UnknownKind {}

impl FromStr for SeatKind {
    type Err = UnknownKind;

    /// A letter from the seating chart: `S` is standard, `V` VIP, `W` wheelchair, `D` sofa.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "S" => Ok(SeatKind::Standard),
            "V" => Ok(SeatKind::Vip),
            "W" => Ok(SeatKind::Wheelchair),
            "D" => Ok(SeatKind::Sofa),
            other => Err(UnknownKind(other.chars().next().unwrap_or(' '))),
        }
    }
}

/// How many seats of each category are in a row written in letters: `"SSVVSS"`.
pub fn count(row: &str) -> Result<Counts, UnknownKind> {
    let mut counts = Counts::default();
    for c in row.chars() {
        match c.to_string().parse()? {
            SeatKind::Standard => counts.standard += 1,
            SeatKind::Vip => counts.vip += 1,
            SeatKind::Wheelchair => counts.wheelchair += 1,
            SeatKind::Sofa => counts.sofa += 1,
        }
    }
    Ok(counts)
}

/// The number of seats by category.
///
/// Since 0.4.0 the struct is `#[non_exhaustive]`: it can't be built with a literal from
/// outside, even with `..Counts::default()`, only taken ready-made, its fields read or
/// changed. In return, a new field no longer breaks other people's code.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Counts {
    /// Standard.
    pub standard: u32,
    /// VIP.
    pub vip: u32,
    /// Wheelchair.
    pub wheelchair: u32,
    /// Sofas: each one counts once, though it seats two viewers.
    pub sofa: u32,
}
