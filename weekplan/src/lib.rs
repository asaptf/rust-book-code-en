//! A week's schedule of screenings by hall: the same as `hallplan`, plus canceling,
//! shifting, and copying a day.
//!
//! This is the version after review. The main rule of the schedule, that screenings
//! in one hall have a break for cleaning between them, is checked in one place,
//! `first_clash`, and every way to schedule a screening goes through it: `add`,
//! `shift`, and `copy_day`.

/// How many minutes it takes to clean the hall between screenings.
pub const CLEANING: u32 = 15;

/// Minutes in a day.
pub const DAY: u32 = 24 * 60;

/// Days in the schedule.
pub const DAYS: u32 = 7;

/// The number of a screening in the schedule, assigned when it's added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u32);

/// A screening: hall, start, and length, with minutes counted from the start of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub hall: u32,
    pub start: u32,
    pub length: u32,
}

impl Session {
    /// The minute from which the hall is free again: end of the screening plus cleaning.
    fn free_from(&self) -> u64 {
        u64::from(self.start) + u64::from(self.length) + u64::from(CLEANING)
    }

    /// Whether two screenings clash with each other.
    fn clashes(&self, other: &Session) -> bool {
        self.hall == other.hall
            && u64::from(self.start) < other.free_from()
            && u64::from(other.start) < self.free_from()
    }
}

/// Why the schedule didn't change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    /// The screening clashes with another one in the same hall; the earliest is named.
    Overlap { with: SessionId },
    /// A screening of zero length.
    Empty,
    /// There's no such screening in the schedule.
    NoSuchSession(SessionId),
    /// The start of the screening or the day number is outside the week.
    OutOfRange,
}

/// A week's schedule.
#[derive(Debug, Default)]
pub struct Schedule {
    sessions: Vec<(SessionId, Session)>,
    next_id: u32,
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    /// The earliest screening that `session` would clash with. The `skip` screening
    /// doesn't count: when shifted, a screening doesn't clash with itself.
    fn first_clash(&self, session: &Session, skip: Option<SessionId>) -> Option<SessionId> {
        self.sessions
            .iter()
            .filter(|(id, other)| Some(*id) != skip && session.clashes(other))
            .min_by_key(|(_, other)| other.start)
            .map(|(id, _)| *id)
    }

    fn push(&mut self, session: Session) -> SessionId {
        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.push((id, session));
        id
    }

    /// Adds a screening and returns its number.
    ///
    /// # Errors
    ///
    /// `Empty` for a screening of zero length, `OutOfRange` if the screening starts
    /// after the end of the week, `Overlap` if it clashes with another one.
    pub fn add(&mut self, session: Session) -> Result<SessionId, EditError> {
        if session.length == 0 {
            return Err(EditError::Empty);
        }
        if session.start >= DAYS * DAY {
            return Err(EditError::OutOfRange);
        }
        if let Some(with) = self.first_clash(&session, None) {
            return Err(EditError::Overlap { with });
        }
        Ok(self.push(session))
    }

    /// The hall's screenings in order of start.
    pub fn hall(&self, hall: u32) -> Vec<Session> {
        let mut list: Vec<Session> =
            self.sessions.iter().map(|(_, s)| *s).filter(|s| s.hall == hall).collect();
        list.sort_by_key(|s| s.start);
        list
    }

    /// Cancels a screening and returns it.
    ///
    /// # Errors
    ///
    /// `NoSuchSession` if there's no such screening: canceling twice is the caller's error.
    pub fn cancel(&mut self, id: SessionId) -> Result<Session, EditError> {
        let index = self.index_of(id)?;
        Ok(self.sessions.remove(index).1)
    }

    /// Shifts a screening by `minutes` minutes, backward too. On an error the schedule
    /// doesn't change.
    ///
    /// # Errors
    ///
    /// `NoSuchSession`, `OutOfRange` if the start leaves the week (including before
    /// zero), `Overlap` if the screening clashes with another one in its new place.
    pub fn shift(&mut self, id: SessionId, minutes: i32) -> Result<(), EditError> {
        let index = self.index_of(id)?;
        let (_, old) = self.sessions[index];
        let start = i64::from(old.start) + i64::from(minutes);
        let start = u32::try_from(start)
            .ok()
            .filter(|start| *start < DAYS * DAY)
            .ok_or(EditError::OutOfRange)?;
        let moved = Session { start, ..old };
        if let Some(with) = self.first_clash(&moved, Some(id)) {
            return Err(EditError::Overlap { with });
        }
        self.sessions[index].1 = moved;
        Ok(())
    }

    /// Copies all screenings of day `from_day` to day `to_day` (days start at zero)
    /// and returns the numbers of the copies. Either all are copied or none.
    ///
    /// # Errors
    ///
    /// `OutOfRange` for a day outside `0..DAYS`, `Overlap` if even one copy clashes
    /// with a screening already in the schedule. Copying a day onto itself always
    /// gives `Overlap`: every copy clashes with its original.
    pub fn copy_day(&mut self, from_day: u32, to_day: u32) -> Result<Vec<SessionId>, EditError> {
        if from_day >= DAYS || to_day >= DAYS {
            return Err(EditError::OutOfRange);
        }
        let day = from_day * DAY..(from_day + 1) * DAY;
        let copies: Vec<Session> = self
            .sessions
            .iter()
            .map(|(_, s)| *s)
            .filter(|s| day.contains(&s.start))
            .map(|s| Session { start: s.start - day.start + to_day * DAY, ..s })
            .collect();
        // Check all the copies first, then add them: otherwise, on an error at the
        // third copy, the first two would already be in the schedule. The copies don't
        // clash with each other: the original day was valid and they all shift equally.
        if let Some(with) = copies.iter().find_map(|copy| self.first_clash(copy, None)) {
            return Err(EditError::Overlap { with });
        }
        Ok(copies.into_iter().map(|copy| self.push(copy)).collect())
    }

    /// How many minutes the hall is taken up by screenings, without cleaning.
    pub fn minutes_booked(&self, hall: u32) -> u64 {
        self.hall(hall).iter().map(|s| u64::from(s.length)).sum()
    }

    fn index_of(&self, id: SessionId) -> Result<usize, EditError> {
        self.sessions.iter().position(|(sid, _)| *sid == id).ok_or(EditError::NoSuchSession(id))
    }
}
