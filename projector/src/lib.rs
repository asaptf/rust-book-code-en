//! A screening that goes through the states "scheduled → on sale → closed",
//! and parsing box office commands with patterns.

use std::marker::PhantomData;

/// The state of a screening. Only types from this crate can be states.
pub trait State: sealed::Sealed {
    /// The name of the state, for the log.
    const NAME: &'static str;
}

mod sealed {
    pub trait Sealed {}
}

/// The screening is scheduled, tickets aren't on sale.
#[derive(Debug)]
pub enum Scheduled {}
/// Sales are open.
#[derive(Debug)]
pub enum Open {}
/// Sales are closed, the screening is running or over.
#[derive(Debug)]
pub enum Closed {}

impl sealed::Sealed for Scheduled {}
impl sealed::Sealed for Open {}
impl sealed::Sealed for Closed {}

impl State for Scheduled {
    const NAME: &'static str = "scheduled";
}
impl State for Open {
    const NAME: &'static str = "sales open";
}
impl State for Closed {
    const NAME: &'static str = "closed";
}

/// A screening in state `S`. The state exists only in the type, not in memory.
#[derive(Debug)]
pub struct Screening<S: State> {
    film: String,
    seats: u32,
    sold: u32,
    state: PhantomData<S>,
}

impl<S: State> Screening<S> {
    pub fn film(&self) -> &str {
        &self.film
    }

    pub fn sold(&self) -> u32 {
        self.sold
    }

    pub fn status(&self) -> &'static str {
        S::NAME
    }

    fn into_state<T: State>(self) -> Screening<T> {
        Screening { film: self.film, seats: self.seats, sold: self.sold, state: PhantomData }
    }
}

impl Screening<Scheduled> {
    pub fn new(film: &str, seats: u32) -> Screening<Scheduled> {
        Screening { film: film.to_string(), seats, sold: 0, state: PhantomData }
    }

    /// Opens sales. The old value is consumed.
    pub fn open_sales(self) -> Screening<Open> {
        self.into_state()
    }
}

impl Screening<Open> {
    /// Sells `count` tickets if there are enough seats.
    pub fn sell(&mut self, count: u32) -> Result<u32, SellError> {
        let free = self.seats - self.sold;
        if count == 0 || count > free {
            return Err(SellError { asked: count, free });
        }
        self.sold += count;
        Ok(self.seats - self.sold)
    }

    pub fn close_sales(self) -> Screening<Closed> {
        self.into_state()
    }
}

/// Not enough seats, or zero tickets requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SellError {
    pub asked: u32,
    pub free: u32,
}

/// A box office command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Sell(u32),
    Close,
    Report,
}

/// Parses a line such as "sell 3", "close", or "report".
pub fn parse_command(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["sell", count] => {
            let Ok(count) = count.parse::<u32>() else {
                return None;
            };
            Some(Command::Sell(count))
        }
        ["close"] => Some(Command::Close),
        ["report" | "rep"] => Some(Command::Report),
        _ => None,
    }
}

/// In words: how many tickets were sold ("билет" is Russian for "ticket").
pub fn describe(sold: u32) -> String {
    let word = match (sold % 10, sold % 100) {
        (_, 11..=14) => "билетов",
        (1, _) => "билет",
        (2..=4, _) => "билета",
        _ => "билетов",
    };
    format!("{sold} {word}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sells_until_full() {
        let mut screening = Screening::new("Stalker", 5).open_sales();
        assert_eq!(screening.sell(3), Ok(2));
        assert_eq!(screening.sell(3), Err(SellError { asked: 3, free: 2 }));
        let closed = screening.close_sales();
        assert_eq!((closed.sold(), closed.status()), (3, "closed"));
        assert_eq!(
            std::mem::size_of::<Screening<Open>>(),
            std::mem::size_of::<Screening<Closed>>()
        );
    }

    #[test]
    fn parses_commands() {
        assert_eq!(parse_command("sell 2"), Some(Command::Sell(2)));
        assert_eq!(parse_command(" rep "), Some(Command::Report));
        assert_eq!(parse_command("sell two"), None);
        assert_eq!(parse_command("sell 2 3"), None);
        assert_eq!(
            [1, 2, 5, 11, 21, 112].map(describe),
            ["1 билет", "2 билета", "5 билетов", "11 билетов", "21 билет", "112 билетов"]
        );
    }
}
