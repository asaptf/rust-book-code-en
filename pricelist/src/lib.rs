//! A movie theater price list: importing prices from text without `f64` or silent losses.

use std::fmt;

/// The price of one film.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Price {
    /// The film title, with no spaces around it.
    pub film: String,
    /// The price in kopecks.
    pub kopecks: u64,
}

/// What is wrong with one line of the price list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineError {
    /// There is no `;`, or more than one.
    Shape,
    /// The film title is empty.
    NoFilm,
    /// The price doesn't look like "rubles[,kopecks]".
    BadPrice,
    /// The price in kopecks doesn't fit in a `u64`.
    TooBig,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Shape => "expected a line like 'film;price'",
            Self::NoFilm => "the film title is empty",
            Self::BadPrice => "the price must look like 350, 350,5 or 350,50",
            Self::TooBig => "the price is too big",
        })
    }
}

/// An error in a line, with its number (counting from one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportError {
    pub line: usize,
    pub error: LineError,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.error)
    }
}

impl std::error::Error for ImportError {}

/// Parses a price in rubles into kopecks, using integers only.
///
/// Rubles are digits only; kopecks are one or two digits after `,` or `.`.
///
/// ```
/// use pricelist::{LineError, parse_kopecks};
///
/// assert_eq!(parse_kopecks("350,50"), Ok(35_050));
/// assert_eq!(parse_kopecks("0.29"), Ok(29));
/// assert_eq!(parse_kopecks("350,555"), Err(LineError::BadPrice));
/// ```
pub fn parse_kopecks(text: &str) -> Result<u64, LineError> {
    let (rubles, cents) = match text.split_once([',', '.']) {
        Some((rubles, cents)) => (rubles, cents),
        None => (text, "00"),
    };
    let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(rubles) || !all_digits(cents) || cents.len() > 2 {
        return Err(LineError::BadPrice);
    }
    // "350,5" is 350 rubles 50 kopecks, not 5.
    let cents = if cents.len() == 1 { format!("{cents}0") } else { cents.to_string() };
    let rubles: u64 = rubles.parse().map_err(|_| LineError::TooBig)?;
    let cents: u64 = cents.parse().map_err(|_| LineError::BadPrice)?;
    rubles.checked_mul(100).and_then(|k| k.checked_add(cents)).ok_or(LineError::TooBig)
}

fn parse_line(line: &str) -> Result<Price, LineError> {
    let (film, price) = line.split_once(';').ok_or(LineError::Shape)?;
    if price.contains(';') {
        return Err(LineError::Shape);
    }
    let film = film.trim();
    if film.is_empty() {
        return Err(LineError::NoFilm);
    }
    Ok(Price { film: film.to_string(), kopecks: parse_kopecks(price.trim())? })
}

/// Imports a price list from lines like "film;price".
///
/// Blank lines are skipped. If even one line is bad, returns the errors of all the bad
/// lines, not just the first: a price list gets corrected in one pass.
///
/// ```
/// use pricelist::{ImportError, LineError, import};
///
/// let prices = import("Dune;350,50\n\nBrother;300").unwrap();
/// assert_eq!(prices.len(), 2);
///
/// let errors = import("Dune;350,50\nBrother\nToon;-5").unwrap_err();
/// assert_eq!(errors, [
///     ImportError { line: 2, error: LineError::Shape },
///     ImportError { line: 3, error: LineError::BadPrice },
/// ]);
/// ```
pub fn import(text: &str) -> Result<Vec<Price>, Vec<ImportError>> {
    let mut prices = Vec::new();
    let mut errors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(price) => prices.push(price),
            Err(error) => errors.push(ImportError { line: index + 1, error }),
        }
    }
    if errors.is_empty() { Ok(prices) } else { Err(errors) }
}

/// How much it costs to buy one ticket to every film on the list.
///
/// `None` if the sum doesn't fit in a `u64`.
pub fn total(prices: &[Price]) -> Option<u64> {
    prices.iter().try_fold(0_u64, |sum, p| sum.checked_add(p.kopecks))
}
