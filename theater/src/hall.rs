//! The hall: rows, selling seats, and revenue.

mod row;

use std::fmt;

use crate::money::Money;
use crate::report;
use row::Row;

/// Why a seat wasn't sold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SellError {
    /// The hall has no such seat.
    NoSuchSeat { row: usize, seat: usize },
    /// The seat is already sold.
    AlreadySold { row: usize, seat: usize },
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::NoSuchSeat { row, seat } => write!(f, "no seat {seat} in row {row}"),
            SellError::AlreadySold { row, seat } => {
                write!(f, "seat {seat} in row {row} is already sold")
            }
        }
    }
}

impl std::error::Error for SellError {}

/// A hall with a single ticket price.
///
/// Invariant: `sold` always equals the number of taken seats across all rows.
/// That's why the fields are private and change only through `sell`.
#[derive(Debug, Clone)]
pub struct Hall {
    name: String,
    rows: Vec<Row>,
    price: Money,
    sold: usize,
}

impl Hall {
    /// An empty hall with `rows` rows of `seats` seats.
    pub fn new(name: &str, rows: usize, seats: usize, price: Money) -> Hall {
        Hall {
            name: name.to_string(),
            rows: (0..rows).map(|_| Row::new(seats)).collect(),
            price,
            sold: 0,
        }
    }

    /// Sells a seat; the row and the seat are counted from one.
    pub fn sell(&mut self, row: usize, seat: usize) -> Result<Money, SellError> {
        let taken = row
            .checked_sub(1)
            .and_then(|r| self.rows.get_mut(r))
            .and_then(|r| r.take(seat))
            .ok_or(SellError::NoSuchSeat { row, seat })?;
        if !taken {
            return Err(SellError::AlreadySold { row, seat });
        }
        self.sold += 1;
        Ok(self.price)
    }

    /// How many seats are sold.
    pub fn sold(&self) -> usize {
        self.sold
    }

    /// The hall's revenue.
    pub fn revenue(&self) -> Money {
        self.price.times(self.sold)
    }

    /// How many seats are free in each row, in row order.
    pub fn free_by_row(&self) -> Vec<usize> {
        self.rows.iter().map(Row::free).collect()
    }

    /// A line for the box office report.
    pub fn summary(&self) -> String {
        report::line(&self.name, self.sold, self.revenue())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_sold_seats() {
        let mut hall = Hall::new("Hall 1", 2, 3, Money::rubles(400));
        assert_eq!(hall.sell(1, 2), Ok(Money::rubles(400)));
        assert_eq!(hall.sell(1, 2), Err(SellError::AlreadySold { row: 1, seat: 2 }));
        assert_eq!(hall.sell(3, 1), Err(SellError::NoSuchSeat { row: 3, seat: 1 }));
        assert_eq!(hall.sold(), 1);
        assert_eq!(hall.free_by_row(), [2, 3]);
        assert_eq!(hall.summary(), "Hall 1: 1 sold, revenue 400,00 ₽");
    }
}
