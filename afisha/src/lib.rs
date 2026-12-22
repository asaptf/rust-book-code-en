//! A film program: schedule lines like `18:30;Stalker;hall 1`, parsed without copying.

/// A screening whose fields point into the original text.
///
/// `'a` is the lifetime of that text: a screening can't outlive the string
/// it was parsed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session<'a> {
    pub time: &'a str,
    pub film: &'a str,
    pub hall: &'a str,
}

impl<'a> Session<'a> {
    /// Parses one line. Empty fields and extra `;` give `None`.
    pub fn parse(line: &'a str) -> Option<Session<'a>> {
        let mut parts = line.split(';').map(str::trim);
        let session = Session { time: parts.next()?, film: parts.next()?, hall: parts.next()? };
        let complete = !session.time.is_empty() && !session.film.is_empty();
        (complete && !session.hall.is_empty() && parts.next().is_none()).then_some(session)
    }

    /// A copy that owns its strings and doesn't depend on the text.
    pub fn to_owned_session(&self) -> OwnedSession {
        OwnedSession {
            time: self.time.to_string(),
            film: self.film.to_string(),
            hall: self.hall.to_string(),
        }
    }
}

/// The same screening, but with strings of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedSession {
    pub time: String,
    pub film: String,
    pub hall: String,
}

/// All the screenings in the text; lines that don't parse are skipped.
pub fn parse_schedule(text: &str) -> Vec<Session<'_>> {
    text.lines().filter_map(Session::parse).collect()
}

/// The longest film title in the schedule.
///
/// The result lives as long as the text, not as long as the slice of screenings.
pub fn longest_title<'a>(sessions: &[Session<'a>]) -> Option<&'a str> {
    sessions.iter().map(|s| s.film).max_by_key(|film| film.chars().count())
}

/// The hour from a string like "18:30". The lifetime comes from the elision rules.
pub fn hour(time: &str) -> &str {
    time.split_once(':').map_or(time, |(hour, _)| hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_skips_bad_lines() {
        let text = String::from("18:30;Andrei Rublev;hall 1\njunk\n21:00; Solaris ;hall 2\n;;\n");
        let sessions = parse_schedule(&text);
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[1].film, "Solaris");
        assert_eq!(longest_title(&sessions), Some("Andrei Rublev"));
        assert_eq!(hour(sessions[1].time), "21");
    }

    #[test]
    fn owned_session_outlives_text() {
        let owned = {
            let text = String::from("10:00;Mirror;hall 3");
            parse_schedule(&text)[0].to_owned_session()
        };
        assert_eq!(owned.film, "Mirror");
    }
}
