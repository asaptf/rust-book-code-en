// The README example is checked along with the tests: `cargo test` runs it as a doctest.
#![doc = include_str!("../README.md")]

/// A seat in a hall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    /// The row, an uppercase Latin letter.
    pub row: char,
    /// The seat number in the row, starting from one.
    pub number: u32,
}

/// Why a seat code didn't parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeatError {
    /// The code doesn't start with a row letter.
    NoRow(String),
    /// The row letter isn't followed by a seat number of 1 or higher.
    BadNumber(String),
}

impl std::fmt::Display for SeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SeatError::NoRow(code) => write!(f, "seat code \"{code}\" has no row letter"),
            SeatError::BadNumber(code) => write!(f, "seat code \"{code}\" has a bad number"),
        }
    }
}

impl std::error::Error for SeatError {}

/// Parses a seat code like "A12". The row can be a lowercase letter too: "a12".
pub fn parse(code: &str) -> Result<Seat, SeatError> {
    let mut chars = code.chars();
    let row = chars
        .next()
        .filter(char::is_ascii_alphabetic)
        .ok_or_else(|| SeatError::NoRow(code.to_string()))?
        .to_ascii_uppercase();
    match chars.as_str().parse::<u32>() {
        Ok(number) if number > 0 => Ok(Seat { row, number }),
        _ => Err(SeatError::BadNumber(code.to_string())),
    }
}

/// Parses a range of seats in one row: "A3-A6" is seats 3 through 6 in row A.
pub fn parse_range(code: &str) -> Option<Vec<Seat>> {
    let (from, to) = code.split_once('-')?;
    let (from, to) = (parse(from).ok()?, parse(to).ok()?);
    if from.row != to.row || from.number > to.number {
        return None;
    }
    Some((from.number..=to.number).map(|number| Seat { row: from.row, number }).collect())
}
