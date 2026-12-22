//! A list of seats that the cashier types as one string: `A1-A4,Б7,Б8`.
//!
//! An item in the list is a seat (`Б7`) or a range of seats in one row (`A1-A4`). A row is
//! one capital letter, Latin or Russian; a seat number is from 1 to [`MAX_NUMBER`].
//! Spaces around items are allowed. No more than [`MAX_SEATS`] seats can be selected
//! at a time.

use std::fmt;

/// The highest seat number in a row.
pub const MAX_NUMBER: u16 = 999;

/// How many seats can be selected at a time.
pub const MAX_SEATS: usize = 50;

/// A seat in the hall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub row: char,
    pub number: u16,
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.row, self.number)
    }
}

/// Why the list of seats wasn't parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    /// An empty string or an empty item (`A1,,A2`).
    Empty,
    /// The item doesn't look like a seat: `{0}` is the item itself.
    BadSeat(String),
    /// A range across two rows (`A5-Б2`) or a backward one (`A5-A1`).
    BadRange(String),
    /// More than [`MAX_SEATS`] seats.
    TooMany,
}

/// Parses a list of seats.
///
/// ```
/// use seatspec::{Seat, parse};
///
/// let seats = parse("A1-A3, Б7").unwrap();
/// assert_eq!(seats.len(), 4);
/// assert_eq!(seats[3], Seat { row: 'Б', number: 7 });
/// ```
pub fn parse(spec: &str) -> Result<Vec<Seat>, SpecError> {
    let mut seats = Vec::new();
    for item in spec.split(',').map(str::trim) {
        if item.is_empty() {
            return Err(SpecError::Empty);
        }
        let (first, last) = match item.split_once('-') {
            Some((a, b)) => (seat(a.trim())?, seat(b.trim())?),
            None => {
                let s = seat(item)?;
                (s, s)
            }
        };
        if first.row != last.row || first.number > last.number {
            return Err(SpecError::BadRange(item.to_string()));
        }
        // Compute the size of the range before expanding it: "A1-A999" is 999 seats,
        // and there's no point in allocating memory for them only to refuse.
        let count = usize::from(last.number - first.number) + 1;
        if seats.len() + count > MAX_SEATS {
            return Err(SpecError::TooMany);
        }
        seats.extend((first.number..=last.number).map(|number| Seat { row: first.row, number }));
    }
    Ok(seats)
}

/// One seat: the capital letter of the row and a number.
fn seat(text: &str) -> Result<Seat, SpecError> {
    let bad = || SpecError::BadSeat(text.to_string());
    let mut chars = text.chars();
    let row = chars.next().ok_or_else(bad)?;
    if !is_row(row) {
        return Err(bad());
    }
    let digits = chars.as_str();
    // `u16::from_str` accepts `+5` too; we need digits only.
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let number: u16 = digits.parse().map_err(|_| bad())?;
    if !(1..=MAX_NUMBER).contains(&number) {
        return Err(bad());
    }
    Ok(Seat { row, number })
}

fn is_row(c: char) -> bool {
    c.is_ascii_uppercase() || ('А'..='Я').contains(&c) || c == 'Ё'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seats(spec: &str) -> Vec<String> {
        parse(spec).unwrap().iter().map(Seat::to_string).collect()
    }

    #[test]
    fn single_seats_and_ranges() {
        assert_eq!(seats("A1-A3,Б7"), ["A1", "A2", "A3", "Б7"]);
        assert_eq!(seats(" C10 - C11 , Ё1 "), ["C10", "C11", "Ё1"]);
        assert_eq!(seats("A5-A5"), ["A5"]);
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        assert_eq!(parse(""), Err(SpecError::Empty));
        assert_eq!(parse("A1,,A2"), Err(SpecError::Empty));
        assert_eq!(parse("a1"), Err(SpecError::BadSeat("a1".into())));
        assert_eq!(parse("A0"), Err(SpecError::BadSeat("A0".into())));
        assert_eq!(parse("A+5"), Err(SpecError::BadSeat("A+5".into())));
        assert_eq!(parse("A1000"), Err(SpecError::BadSeat("A1000".into())));
        assert_eq!(parse("A5-A1"), Err(SpecError::BadRange("A5-A1".into())));
        assert_eq!(parse("A1-Б2"), Err(SpecError::BadRange("A1-Б2".into())));
    }

    #[test]
    fn the_limit_counts_seats_not_items() {
        assert_eq!(parse("A1-A50").unwrap().len(), MAX_SEATS);
        assert_eq!(parse("A1-A50,Б1"), Err(SpecError::TooMany));
        assert_eq!(parse("A1-A999"), Err(SpecError::TooMany));
    }
}
