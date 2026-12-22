//! A schedule of screenings for the halls of a movie theater.
//!
//! Screenings in the same hall need a break between them for cleaning. The rules are
//! written as tests in `tests/plan.rs`: they are what the task started from.

/// How many minutes it takes to clean a hall between screenings.
pub const CLEANING: u32 = 15;

/// The number of a screening in the schedule, assigned when it is added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(pub u32);

/// A screening: the hall, the start in minutes from the start of the week, and the length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub hall: u32,
    pub start: u32,
    pub length: u32,
}

impl Session {
    /// The minute when the hall is free again: the end of the screening plus cleaning.
    /// We count in `u64` so that a screening at the end of the week doesn't overflow `u32`.
    fn free_from(&self) -> u64 {
        u64::from(self.start) + u64::from(self.length) + u64::from(CLEANING)
    }

    /// Whether two screenings conflict with each other.
    fn clashes(&self, other: &Session) -> bool {
        self.hall == other.hall
            && u64::from(self.start) < other.free_from()
            && u64::from(other.start) < self.free_from()
    }
}

/// Why the screening wasn't added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddError {
    /// It conflicts with a screening in the same hall; the earliest such one is named.
    Overlap { with: SessionId },
    /// The screening has zero length.
    Empty,
}

/// The schedule for a week.
#[derive(Debug, Default)]
pub struct Schedule {
    sessions: Vec<(SessionId, Session)>,
    next_id: u32,
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a screening and returns its number.
    ///
    /// ```
    /// use hallplan::{AddError, Schedule, Session};
    ///
    /// let mut plan = Schedule::new();
    /// let dune = plan.add(Session { hall: 1, start: 600, length: 120 }).unwrap();
    /// // 720 is the end of "Dune", 735 is when the hall is clean.
    /// assert!(plan.add(Session { hall: 1, start: 735, length: 90 }).is_ok());
    /// assert_eq!(
    ///     plan.add(Session { hall: 1, start: 730, length: 90 }),
    ///     Err(AddError::Overlap { with: dune }),
    /// );
    /// ```
    pub fn add(&mut self, session: Session) -> Result<SessionId, AddError> {
        if session.length == 0 {
            return Err(AddError::Empty);
        }
        let first_clash = self
            .sessions
            .iter()
            .filter(|(_, other)| session.clashes(other))
            .min_by_key(|(_, other)| other.start);
        if let Some((with, _)) = first_clash {
            return Err(AddError::Overlap { with: *with });
        }
        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.push((id, session));
        Ok(id)
    }

    /// The screenings of a hall in order of their start.
    pub fn hall(&self, hall: u32) -> Vec<Session> {
        let mut list: Vec<Session> =
            self.sessions.iter().map(|(_, s)| *s).filter(|s| s.hall == hall).collect();
        list.sort_by_key(|s| s.start);
        list
    }
}
