//! A movie theater's sales report: export to JSON and parsing a screening's date.
//!
//! There are crates for both jobs (`serde_json`, `chrono`, `jiff`, `time`), but here
//! they're written with the standard library. We need a single, fixed JSON format,
//! and the date is one string with no time zones. It's about a hundred lines of our
//! own code against fourteen third-party crates, eight places where someone else's
//! code runs during the build, and one crate that RustSec has marked as
//! unmaintained.

use std::fmt::Write as _;

/// One film's sales for a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub film: String,
    pub seats: u32,
    pub revenue_kopecks: u64,
}

/// Revenue for the day, in kopecks.
pub fn total(sales: &[Sale]) -> u64 {
    sales.iter().map(|s| s.revenue_kopecks).sum()
}

/// Exports sales to JSON for accounting: an array of objects with the fields
/// `film`, `seats`, `revenue_kopecks`, with no spaces between elements.
///
/// ```
/// use salesreport::{Sale, to_json};
///
/// let dune = Sale { film: "Dune".to_string(), seats: 120, revenue_kopecks: 4_500_000 };
/// assert_eq!(to_json(&[dune]), r#"[{"film":"Dune","seats":120,"revenue_kopecks":4500000}]"#);
/// ```
pub fn to_json(sales: &[Sale]) -> String {
    let mut json = String::from("[");
    for (i, sale) in sales.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        json.push_str(r#"{"film":"#);
        push_json_string(&mut json, &sale.film);
        // Writing to a `String` doesn't return errors: `fmt::Error` can't happen here.
        let _ =
            write!(json, r#","seats":{},"revenue_kopecks":{}}}"#, sale.seats, sale.revenue_kopecks);
    }
    json.push(']');
    json
}

/// A JSON string in quotes. Only the quotation mark, the backslash, and the control
/// characters U+0000–U+001F have to be escaped (RFC 8259, Section 7); the rest of
/// Unicode can be written as is.
fn push_json_string(json: &mut String, text: &str) {
    json.push('"');
    for ch in text.chars() {
        match ch {
            '"' => json.push_str(r#"\""#),
            '\\' => json.push_str(r"\\"),
            '\n' => json.push_str(r"\n"),
            '\r' => json.push_str(r"\r"),
            '\t' => json.push_str(r"\t"),
            '\u{0}'..='\u{1f}' => {
                let _ = write!(json, r"\u{:04x}", u32::from(ch));
            }
            _ => json.push(ch),
        }
    }
    json.push('"');
}

/// The date and time of a screening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Why a screening's date couldn't be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhenError {
    /// The string doesn't look like `YYYY-MM-DD HH:MM`.
    Format,
    /// The format is right, but there's no such date or time.
    OutOfRange,
}

/// Parses a screening's date like `2026-12-19 19:30`: exactly that length, ASCII digits,
/// a year from 0001 to 9999 in the Gregorian calendar.
///
/// ```
/// use salesreport::{WhenError, parse_when};
///
/// assert!(parse_when("2028-02-29 19:30").is_ok());
/// assert_eq!(parse_when("2026-02-29 19:30"), Err(WhenError::OutOfRange));
/// assert_eq!(parse_when("2026-2-9 19:30"), Err(WhenError::Format));
/// ```
pub fn parse_when(text: &str) -> Result<When, WhenError> {
    const PATTERN: &[u8; 16] = b"dddd-dd-dd dd:dd";
    let bytes = text.as_bytes();
    let shape_ok = bytes.len() == PATTERN.len()
        && bytes.iter().zip(PATTERN).all(|(&b, &p)| match p {
            b'd' => b.is_ascii_digit(),
            _ => b == p,
        });
    if !shape_ok {
        return Err(WhenError::Format);
    }
    // The shape is checked: from here on, only ASCII digits in known places. We build
    // the number ourselves, not with `str::parse`, which would accept `+12` too.
    let number = |from: usize, to: usize| {
        bytes[from..to].iter().fold(0u16, |n, &b| n * 10 + u16::from(b - b'0'))
    };
    let year = number(0, 4);
    let [month, day, hour, minute] = [number(5, 7), number(8, 10), number(11, 13), number(14, 16)]
        .map(|n| {
            // Two digits are at most 99, which always fits in a `u8`.
            u8::try_from(n).unwrap_or(u8::MAX)
        });
    let in_range =
        year >= 1 && (1..=days_in_month(year, month)).contains(&day) && hour <= 23 && minute <= 59;
    if !in_range {
        return Err(WhenError::OutOfRange);
    }
    Ok(When { year, month, day, hour, minute })
}

/// Days in a month; 0 for a month that doesn't exist.
fn days_in_month(year: u16, month: u8) -> u8 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}
