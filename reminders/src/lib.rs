//! Text message reminders about a screening. The time and the gateway are hidden behind
//! traits so that tests can replace them.

use std::fmt;

/// Minutes since midnight.
pub type Minutes = u32;

/// A source of the current time.
pub trait Clock {
    fn now(&self) -> Minutes;
}

/// An SMS gateway. It sends a text longer than [`SMS_LIMIT`] characters as several messages
/// and charges for each one separately, so we don't write longer texts.
pub trait Sms {
    fn send(&self, phone: &str, text: &str) -> Result<(), SmsError>;
}

/// Why the gateway didn't send a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmsError {
    /// The number doesn't exist; there's no point in trying again.
    BadNumber,
    /// The gateway is unavailable; the others can't be sent this time either.
    Unavailable,
}

/// A booking that may need a reminder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    pub phone: String,
    pub film: String,
    pub starts_at: Minutes,
    pub reminded: bool,
}

/// Characters in one text message if it has Cyrillic, '…', or anything else outside GSM-7.
pub const SMS_LIMIT: usize = 70;

/// How many minutes before the start we send a reminder.
pub const AHEAD: Minutes = 60;

/// The result of one pass.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub sent: Vec<String>,
    pub bad_numbers: Vec<String>,
    /// Not sent because the gateway is unavailable; we'll try on the next pass.
    pub postponed: Vec<String>,
}

/// The reminder text, no longer than [`SMS_LIMIT`] characters: a long film title is cut
/// and ends in an ellipsis.
pub fn message(booking: &Booking) -> String {
    let (hours, minutes) = (booking.starts_at / 60, booking.starts_at % 60);
    let text = |film: &str| format!("\"{film}\" starts at {hours:02}:{minutes:02}. See you there!");
    let full = text(&booking.film);
    let extra = full.chars().count().saturating_sub(SMS_LIMIT);
    if extra == 0 {
        return full;
    }
    let keep = booking.film.chars().count().saturating_sub(extra + 1);
    let short: String = booking.film.chars().take(keep).chain(['…']).collect();
    text(&short)
}

/// Sends reminders about screenings that start within the next hour to those who haven't
/// been reminded yet. Bookings that were notified successfully are marked `reminded`.
///
/// A bad number doesn't hold up the others. If the gateway is unavailable, the remaining
/// reminders are postponed until the next pass, with no further attempts to send.
pub fn remind(bookings: &mut [Booking], clock: &impl Clock, sms: &impl Sms) -> Report {
    let now = clock.now();
    let mut report = Report::default();
    let mut gateway_down = false;
    for booking in bookings.iter_mut() {
        let due = booking.starts_at > now && booking.starts_at - now <= AHEAD;
        if booking.reminded || !due {
            continue;
        }
        if gateway_down {
            report.postponed.push(booking.phone.clone());
            continue;
        }
        match sms.send(&booking.phone, &message(booking)) {
            Ok(()) => {
                booking.reminded = true;
                report.sent.push(booking.phone.clone());
            }
            Err(SmsError::BadNumber) => report.bad_numbers.push(booking.phone.clone()),
            Err(SmsError::Unavailable) => {
                gateway_down = true;
                report.postponed.push(booking.phone.clone());
            }
        }
    }
    report
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "sent: {}", self.sent.len())?;
        for phone in &self.sent {
            writeln!(f, "  {phone}")?;
        }
        writeln!(f, "bad numbers: {}", self.bad_numbers.len())?;
        for phone in &self.bad_numbers {
            writeln!(f, "  {phone}")?;
        }
        write!(f, "postponed: {}", self.postponed.len())?;
        for phone in &self.postponed {
            write!(f, "\n  {phone}")?;
        }
        Ok(())
    }
}
