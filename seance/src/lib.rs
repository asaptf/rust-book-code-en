//! A schedule of screenings from a text file.
//!
//! The format: one line is one screening, with fields separated by `;`:
//! `2026-12-19 19:30;Dune;1;155` is the start, film, hall, and length in minutes.
//! Empty lines and lines that start with `#` are skipped.

use std::fmt;

/// A screening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// The start as `YYYY-MM-DD HH:MM`; strings like this sort as dates.
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

impl Session {
    /// The date of the screening, `YYYY-MM-DD`.
    pub fn date(&self) -> &str {
        self.start.split(' ').next().unwrap_or("")
    }
}

/// What's wrong with a line of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// The number of fields isn't four.
    Fields(usize),
    /// The start isn't in the form `YYYY-MM-DD HH:MM`.
    Start,
    /// The hall or the length isn't a positive number.
    Number(String),
}

/// A parse error with a line number (starting from one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub kind: ErrorKind,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: ", self.line)?;
        match &self.kind {
            ErrorKind::Fields(n) => write!(f, "expected 4 fields separated by `;`, found {n}"),
            ErrorKind::Start => write!(f, "the start must look like 2026-12-19 19:30"),
            ErrorKind::Number(s) => write!(f, "`{s}` is not a positive number"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a schedule file.
pub fn parse_schedule(text: &str) -> Result<Vec<Session>, ParseError> {
    let mut sessions = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let error = |kind| ParseError { line: i + 1, kind };
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        let [start, film, hall, minutes] = fields[..] else {
            return Err(error(ErrorKind::Fields(fields.len())));
        };
        if !looks_like_start(start) {
            return Err(error(ErrorKind::Start));
        }
        let number = |s: &str| match s.parse::<u32>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(error(ErrorKind::Number(s.to_string()))),
        };
        sessions.push(Session {
            start: start.to_string(),
            film: film.to_string(),
            hall: number(hall)?,
            minutes: number(minutes)?,
        });
    }
    Ok(sessions)
}

fn looks_like_start(s: &str) -> bool {
    let pattern = b"dddd-dd-dd dd:dd";
    s.len() == pattern.len()
        && s.bytes().zip(pattern).all(|(b, &p)| if p == b'd' { b.is_ascii_digit() } else { b == p })
}
