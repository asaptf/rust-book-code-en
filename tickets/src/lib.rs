//! Kinds of tickets and states of the seats in a row. Chapter 11: enums and `match`.

use std::fmt;

/// Money in kopecks, as in chapter 10.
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
    /// Student, with a student ID.
    Student,
    /// Child: free under 6, half price from 6 up.
    Child { age: u8 },
    /// Complimentary, free.
    Invitation,
}

impl Ticket {
    /// The discount in percent.
    pub fn discount(self) -> u8 {
        match self {
            Ticket::Adult => 0,
            Ticket::Student => 15,
            Ticket::Child { age } if age < 6 => 100,
            Ticket::Child { .. } => 50,
            Ticket::Invitation => 100,
        }
    }

    /// Whether an ID has to be shown at the door.
    pub fn needs_document(self) -> bool {
        match self {
            Ticket::Student | Ticket::Child { .. } => true,
            Ticket::Adult | Ticket::Invitation => false,
        }
    }

    /// The name for the receipt.
    pub fn label(self) -> &'static str {
        match self {
            Ticket::Adult => "adult",
            Ticket::Student => "student",
            Ticket::Child { .. } => "child",
            Ticket::Invitation => "complimentary",
        }
    }
}

/// The state of a seat. Each state has only the data that belongs to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seat {
    /// Free.
    Free,
    /// Reserved under a name.
    Reserved { name: String },
    /// Sold: which ticket and how much was paid.
    Sold { ticket: Ticket, paid: Money },
}

/// A row of seats.
#[derive(Debug, Clone)]
pub struct Row {
    seats: Vec<Seat>,
}

impl Row {
    /// A row of `len` free seats.
    pub fn new(len: usize) -> Row {
        Row { seats: vec![Seat::Free; len] }
    }

    /// The seat with this number, if there is one.
    pub fn seat(&self, i: usize) -> Option<&Seat> {
        self.seats.get(i)
    }

    /// Reserves a free seat. `false` if there's no such seat or it isn't free.
    pub fn reserve(&mut self, i: usize, name: &str) -> bool {
        match self.seats.get_mut(i) {
            Some(seat @ Seat::Free) => {
                *seat = Seat::Reserved { name: name.to_string() };
                true
            }
            _ => false,
        }
    }

    /// Sells a free or reserved seat. Returns the price.
    pub fn sell(&mut self, i: usize, ticket: Ticket, base: Money) -> Option<Money> {
        let seat = self.seats.get_mut(i)?;
        if let Seat::Sold { .. } = seat {
            return None;
        }
        let paid = base.percent_off(ticket.discount());
        *seat = Seat::Sold { ticket, paid };
        Some(paid)
    }

    /// Cancels a reservation or a sale. Returns the amount to refund:
    /// `Some(Money::ZERO)` for a reservation, `None` if there's nothing to cancel.
    pub fn cancel(&mut self, i: usize) -> Option<Money> {
        let seat = self.seats.get_mut(i)?;
        let refund = match seat {
            Seat::Free => return None,
            Seat::Reserved { .. } => Money::ZERO,
            Seat::Sold { paid, .. } => *paid,
        };
        *seat = Seat::Free;
        Some(refund)
    }

    /// The revenue of the row.
    pub fn revenue(&self) -> Money {
        let mut total = Money::ZERO;
        for seat in &self.seats {
            if let Seat::Sold { paid, .. } = seat {
                total = total.plus(*paid);
            }
        }
        total
    }

    /// The row as one string: `.` is free, `r` is reserved, `x` is sold.
    pub fn render(&self) -> String {
        self.seats
            .iter()
            .map(|seat| match seat {
                Seat::Free => '.',
                Seat::Reserved { .. } => 'r',
                Seat::Sold { .. } => 'x',
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discounts() {
        assert_eq!(Ticket::Adult.discount(), 0);
        assert_eq!(Ticket::Child { age: 5 }.discount(), 100);
        assert_eq!(Ticket::Child { age: 6 }.discount(), 50);
        assert!(Ticket::Student.needs_document());
        assert!(!Ticket::Invitation.needs_document());
    }

    #[test]
    fn reserved_seat_can_be_sold_but_not_reserved_again() {
        let mut row = Row::new(3);
        assert!(row.reserve(1, "Ivanov"));
        assert!(!row.reserve(1, "Petrov"));
        let base = Money::rubles(400);
        assert_eq!(row.sell(1, Ticket::Student, base), Some(Money::rubles(340)));
        assert_eq!(row.sell(1, Ticket::Adult, base), None);
        assert_eq!(row.render(), ".x.");
    }

    #[test]
    fn cancel_refunds_what_was_paid() {
        let mut row = Row::new(2);
        row.sell(0, Ticket::Child { age: 8 }, Money::rubles(400));
        row.reserve(1, "Sidorova");
        assert_eq!(row.revenue(), Money::rubles(200));
        assert_eq!(row.cancel(0), Some(Money::rubles(200)));
        assert_eq!(row.cancel(1), Some(Money::ZERO));
        assert_eq!(row.cancel(1), None);
        assert_eq!(row.cancel(9), None);
        assert_eq!(row.revenue(), Money::ZERO);
    }
}
