//! Ticket orders from a text file. Chapter 12: errors as values.
//!
//! An order line is "row seat ticket", for example `3 5 student`. Rows and seats
//! in the file are counted from one, as on a ticket; inside the program, from zero.

use std::fmt;
use std::num::ParseIntError;

use thiserror::Error;

/// Money in kopecks, as in chapters 10–11.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64);

impl Money {
    /// Zero rubles.
    pub const ZERO: Money = Money(0);

    /// A whole number of rubles.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// The sum of two amounts.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// The price with a discount of `percent` percent, kopecks rounded down.
    pub fn percent_off(self, percent: u8) -> Money {
        let keep = 100 - u64::from(percent.min(100));
        Money(self.0 * keep / 100)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// The kind of ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticket {
    /// Full price.
    Adult,
    /// Student, 15% off.
    Student,
    /// Child, 50% off.
    Child,
}

impl Ticket {
    /// The discount in percent.
    pub fn discount(self) -> u8 {
        match self {
            Ticket::Adult => 0,
            Ticket::Student => 15,
            Ticket::Child => 50,
        }
    }
}

/// One order: the row and the seat (from zero) and the kind of ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub row: usize,
    pub seat: usize,
    pub ticket: Ticket,
}

/// What can be wrong with an order line.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("expected \"row seat ticket\", word count is {0}")]
    WordCount(usize),
    #[error("\"{text}\" is not a number")]
    NotANumber { text: String, source: ParseIntError },
    #[error("rows and seats are counted from 1")]
    Zero,
    #[error("unknown ticket \"{0}\"")]
    UnknownTicket(String),
}

/// Why a seat couldn't be sold.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SellError {
    #[error("there is no seat {seat} in row {row}")]
    NoSuchSeat { row: usize, seat: usize },
    #[error("seat {seat} in row {row} is already sold")]
    AlreadySold { row: usize, seat: usize },
}

/// Any error in handling an order.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OrderError {
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Sell(#[from] SellError),
}

/// An error with the line number in the file.
#[derive(Debug, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub error: OrderError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.error)
    }
}

/// Parses an order line.
pub fn parse_order(line: &str) -> Result<Order, ParseError> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [row, seat, ticket] = words[..] else {
        return Err(ParseError::WordCount(words.len()));
    };
    Ok(Order { row: number(row)?, seat: number(seat)?, ticket: parse_ticket(ticket)? })
}

/// Turns a number counted from one into an index counted from zero.
fn number(text: &str) -> Result<usize, ParseError> {
    let n: usize =
        text.parse().map_err(|source| ParseError::NotANumber { text: text.to_string(), source })?;
    n.checked_sub(1).ok_or(ParseError::Zero)
}

fn parse_ticket(word: &str) -> Result<Ticket, ParseError> {
    match word {
        "adult" => Ok(Ticket::Adult),
        "student" => Ok(Ticket::Student),
        "child" => Ok(Ticket::Child),
        other => Err(ParseError::UnknownTicket(other.to_string())),
    }
}

/// A hall with a base ticket price.
#[derive(Debug, Clone)]
pub struct Hall {
    seats: Vec<Vec<bool>>,
    base: Money,
}

impl Hall {
    /// An empty hall with `rows` rows of `cols` seats.
    pub fn new(rows: usize, cols: usize, base: Money) -> Hall {
        Hall { seats: vec![vec![false; cols]; rows], base }
    }

    /// Sells the seat in the order and returns the price.
    pub fn sell(&mut self, order: Order) -> Result<Money, SellError> {
        let human = (order.row + 1, order.seat + 1);
        let seat = self
            .seats
            .get_mut(order.row)
            .and_then(|row| row.get_mut(order.seat))
            .ok_or(SellError::NoSuchSeat { row: human.0, seat: human.1 })?;
        if *seat {
            return Err(SellError::AlreadySold { row: human.0, seat: human.1 });
        }
        *seat = true;
        Ok(self.base.percent_off(order.ticket.discount()))
    }
}

/// The result of processing a file: what was sold, what wasn't, and the revenue.
#[derive(Debug, Default)]
pub struct Report {
    pub sold: Vec<(Order, Money)>,
    pub errors: Vec<LineError>,
}

impl Report {
    /// The revenue from the tickets sold.
    pub fn revenue(&self) -> Money {
        self.sold.iter().fold(Money::ZERO, |total, (_, paid)| total.plus(*paid))
    }
}

/// Processes all the lines. Skips empty lines and lines that start with `#`.
/// An error in one line doesn't stop the rest.
pub fn process(hall: &mut Hall, text: &str) -> Report {
    let mut report = Report::default();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match handle(hall, line) {
            Ok(sale) => report.sold.push(sale),
            Err(error) => report.errors.push(LineError { line: i + 1, error }),
        }
    }
    report
}

fn handle(hall: &mut Hall, line: &str) -> Result<(Order, Money), OrderError> {
    let order = parse_order(line)?;
    let paid = hall.sell(order)?;
    Ok((order, paid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_line() {
        let order = parse_order("3 5 student").unwrap();
        assert_eq!(order, Order { row: 2, seat: 4, ticket: Ticket::Student });
    }

    #[test]
    fn reports_what_is_wrong() {
        assert_eq!(parse_order("3 5"), Err(ParseError::WordCount(2)));
        assert_eq!(parse_order("0 1 adult"), Err(ParseError::Zero));
        assert_eq!(
            parse_order("3 5 pensioner"),
            Err(ParseError::UnknownTicket("pensioner".to_string()))
        );
        let err = parse_order("3 x child").unwrap_err();
        assert_eq!(err.to_string(), "\"x\" is not a number");
    }

    #[test]
    fn bad_lines_do_not_stop_the_rest() {
        let mut hall = Hall::new(2, 2, Money::rubles(400));
        let report = process(&mut hall, "1 1 adult\n1 1 child\n\n9 9 adult\n2 2 child\n");
        assert_eq!(report.sold.len(), 2);
        assert_eq!(report.revenue(), Money::rubles(600));
        let messages: Vec<String> = report.errors.iter().map(|e| e.to_string()).collect();
        assert_eq!(
            messages,
            ["line 2: seat 1 in row 1 is already sold", "line 4: there is no seat 9 in row 9",]
        );
    }
}
