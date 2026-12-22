//! A club for regular moviegoers: bonuses, halls, the film program.
//!
//! In the original version none of the three functions compiled: E0502, E0499, and E0515.
//! Here they are fixed in a way that doesn't need `clone`, `RefCell`, or `'static`.

use std::cmp::Ordering;

/// A moviegoer in the club.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    pub id: u32,
    pub name: String,
    pub visits: u32,
}

/// The club: its moviegoers and a log of the bonuses awarded.
#[derive(Debug, Default)]
pub struct Club {
    pub guests: Vec<Guest>,
    pub bonus_log: Vec<u32>,
    pub points_issued: u64,
}

/// The bonus log, separate from the guest list: it can change while the list is being read.
struct Ledger<'a> {
    log: &'a mut Vec<u32>,
    issued: &'a mut u64,
}

impl Ledger<'_> {
    fn award(&mut self, id: u32) {
        self.log.push(id);
        *self.issued += 100;
    }
}

impl Club {
    /// Awards 100 points to everyone with at least 10 visits.
    pub fn give_bonuses(&mut self) {
        // E0502 came from `self.award(..)`: the method takes all of `&mut self`, while the
        // loop already holds `&self.guests`. We take the struct apart into fields: the
        // compiler treats borrows of different fields as independent.
        let Club { guests, bonus_log, points_issued } = self;
        let mut ledger = Ledger { log: bonus_log, issued: points_issued };
        for guest in guests.iter().filter(|g| g.visits >= 10) {
            ledger.award(guest.id);
        }
    }
}

/// A hall: its number and the list of taken seats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hall {
    pub number: u32,
    pub taken: Vec<u32>,
}

/// Why the audience wasn't moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    /// `from` and `to` are the same hall.
    SameHall,
    /// There is no such index in the list of halls.
    NoSuchHall(usize),
}

/// Moves all the taken seats from hall `from` to hall `to` (indices into `halls`).
///
/// ```
/// use loyalclub::{Hall, MoveError, move_audience};
///
/// let mut halls = [Hall { number: 1, taken: vec![5] }, Hall { number: 2, taken: vec![] }];
/// assert_eq!(move_audience(&mut halls, 0, 1), Ok(()));
/// assert_eq!(halls[1].taken, [5]);
/// assert_eq!(move_audience(&mut halls, 1, 1), Err(MoveError::SameHall));
/// assert_eq!(move_audience(&mut halls, 0, 7), Err(MoveError::NoSuchHall(7)));
/// ```
pub fn move_audience(halls: &mut [Hall], from: usize, to: usize) -> Result<(), MoveError> {
    for index in [from, to] {
        if index >= halls.len() {
            return Err(MoveError::NoSuchHall(index));
        }
    }
    // E0499: two `&mut` into one slice. `split_at_mut` cuts the slice into two parts
    // that don't overlap, and each of them can give out its own `&mut`.
    // (`get_disjoint_mut` does the same in less code, but it's stable since Rust 1.86,
    // and the workspace MSRV is 1.85.)
    // The indices are checked above, so `[ ]` below won't go out of bounds.
    let (source, target) = match from.cmp(&to) {
        Ordering::Equal => return Err(MoveError::SameHall),
        Ordering::Less => {
            let (left, right) = halls.split_at_mut(to);
            (&mut left[from], &mut right[0])
        }
        Ordering::Greater => {
            let (left, right) = halls.split_at_mut(from);
            (&mut right[0], &mut left[to])
        }
    };
    target.taken.append(&mut source.taken);
    Ok(())
}

/// The program: film titles.
#[derive(Debug, Default)]
pub struct Poster {
    pub films: Vec<String>,
}

impl Poster {
    /// The longest title, in capital letters, for the banner.
    ///
    /// E0515: the capital letters are a new string that isn't in `self`, and we can't
    /// return a reference to it. We return a `String`. No films means an empty string.
    pub fn banner(&self) -> String {
        self.films
            .iter()
            .map(|title| title.to_uppercase())
            .max_by_key(|title| title.chars().count())
            .unwrap_or_default()
    }
}
