//! One row of the hall. The module is private: rows can't be seen from outside the crate.

/// A row of seats; `true` means the seat is sold.
#[derive(Debug, Clone)]
pub(super) struct Row {
    seats: Vec<bool>,
}

impl Row {
    pub(super) fn new(seats: usize) -> Row {
        Row { seats: vec![false; seats] }
    }

    /// Takes a seat (counted from one). `None` if there's no such seat,
    /// `Some(false)` if it's already taken.
    pub(super) fn take(&mut self, seat: usize) -> Option<bool> {
        let place = self.seats.get_mut(seat.checked_sub(1)?)?;
        if *place {
            return Some(false);
        }
        *place = true;
        Some(true)
    }

    pub(super) fn free(&self) -> usize {
        self.seats.iter().filter(|taken| !**taken).count()
    }
}
