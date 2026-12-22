//! A movie theater's repertoire: screenings in halls, with no overlaps.
//!
//! Between screenings a hall needs cleaning, [`CLEANING`] minutes.
//! HTTP lives in the [`api`] module; the rest of the library knows nothing about it.

pub mod api;

use std::collections::BTreeMap;
use std::fmt;

/// Minutes for cleaning a hall between screenings.
pub const CLEANING: u32 = 15;

/// Screening number; issued by [`Repertoire::add`].
pub type SessionId = u64;

/// A screening somebody wants to put on the schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSession {
    /// Start time, `YYYY-MM-DD HH:MM`.
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

/// A screening on the schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: SessionId,
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

/// Why a screening wasn't scheduled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddError {
    /// The start isn't in the form `YYYY-MM-DD HH:MM`, or there's no such date.
    BadStart,
    /// The film title is empty.
    NoFilm,
    /// The hall or the length is zero; the length is over a day.
    BadNumber,
    /// Overlaps screening `with` in the same hall (cleaning included).
    Overlap { with: SessionId },
}

impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddError::BadStart => write!(f, "the start time must look like 2026-12-19 19:30"),
            AddError::NoFilm => write!(f, "no film given"),
            AddError::BadNumber => {
                write!(f, "hall and minutes must be positive, and a screening no longer than a day")
            }
            AddError::Overlap { with } => write!(f, "the hall is taken: overlaps screening {with}"),
        }
    }
}

impl std::error::Error for AddError {}

/// The schedule.
#[derive(Debug, Default)]
pub struct Repertoire {
    sessions: BTreeMap<SessionId, (Session, u64)>,
    next_id: SessionId,
}

impl Repertoire {
    pub fn new() -> Self {
        Self::default()
    }

    /// Schedules a screening if the hall is free, counting the cleaning before and after.
    pub fn add(&mut self, new: NewSession) -> Result<Session, AddError> {
        let begin = minutes_since_epoch(&new.start).ok_or(AddError::BadStart)?;
        if new.film.trim().is_empty() {
            return Err(AddError::NoFilm);
        }
        if new.hall == 0 || new.minutes == 0 || new.minutes > 24 * 60 {
            return Err(AddError::BadNumber);
        }
        let end = begin + u64::from(new.minutes);
        let clash = self.sessions.values().find(|(s, b)| {
            s.hall == new.hall
                && begin < b + u64::from(s.minutes) + u64::from(CLEANING)
                && *b < end + u64::from(CLEANING)
        });
        if let Some((s, _)) = clash {
            return Err(AddError::Overlap { with: s.id });
        }
        self.next_id += 1;
        let session = Session {
            id: self.next_id,
            start: new.start,
            film: new.film.trim().to_string(),
            hall: new.hall,
            minutes: new.minutes,
        };
        self.sessions.insert(session.id, (session.clone(), begin));
        Ok(session)
    }

    pub fn get(&self, id: SessionId) -> Option<&Session> {
        self.sessions.get(&id).map(|(s, _)| s)
    }

    /// Takes a screening off the schedule; `None` if there's no such screening.
    pub fn remove(&mut self, id: SessionId) -> Option<Session> {
        self.sessions.remove(&id).map(|(s, _)| s)
    }

    /// All screenings in order of start time.
    pub fn sessions(&self) -> Vec<&Session> {
        let mut all: Vec<&(Session, u64)> = self.sessions.values().collect();
        all.sort_by_key(|(s, b)| (*b, s.id));
        all.into_iter().map(|(s, _)| s).collect()
    }
}

/// Minutes since 1970-01-01 00:00 for `YYYY-MM-DD HH:MM`; `None` if the string isn't that.
fn minutes_since_epoch(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    let pattern = b"dddd-dd-dd dd:dd";
    if b.len() != pattern.len()
        || !b
            .iter()
            .zip(pattern)
            .all(|(c, &p)| if p == b'd' { c.is_ascii_digit() } else { *c == p })
    {
        return None;
    }
    let num =
        |r: std::ops::Range<usize>| b[r].iter().fold(0u32, |n, c| n * 10 + u32::from(c - b'0'));
    let (year, month, day, hour, minute) =
        (num(0..4), num(5..7), num(8..10), num(11..13), num(14..16));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if year < 1970 || day == 0 || day > days_in_month || hour > 23 || minute > 59 {
        return None;
    }
    // Days since 1970-01-01, by the formula for the Gregorian calendar.
    let (y, m) = if month <= 2 { (year - 1, month + 9) } else { (year, month - 3) };
    let era = y / 400;
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = u64::from(era) * 146_097 + u64::from(doe) - 719_468;
    Some(days * 24 * 60 + u64::from(hour) * 60 + u64::from(minute))
}
