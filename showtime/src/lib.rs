//! A screening at a movie theater: the hall, the ticket price, and the revenue. Chapter 10
//! gathers the data of earlier chapters into structs and turns functions into methods.

use std::fmt;

/// Money in kopecks. The field is private: code outside can't create a `Money`
/// from an arbitrary number or accidentally add money to seats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64);

impl Money {
    /// Zero rubles.
    pub const ZERO: Money = Money(0);

    /// A whole number of rubles.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// The amount in kopecks.
    pub fn kopecks(self) -> u64 {
        self.0
    }

    /// The sum of two amounts.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// The price with a discount of `percent` percent. Kopecks are rounded down,
    /// in the moviegoer's favor. A discount over 100% counts as 100%.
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

/// A hall: its name and seats, where `true` means "taken".
#[derive(Debug, Clone)]
pub struct Hall {
    name: String,
    seats: Vec<Vec<bool>>,
}

impl Hall {
    /// An empty hall with `rows` rows of `cols` seats.
    pub fn new(name: &str, rows: usize, cols: usize) -> Hall {
        Hall { name: name.to_string(), seats: vec![vec![false; cols]; rows] }
    }

    /// The name of the hall.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How many seats are free.
    pub fn free_seats(&self) -> usize {
        self.seats.iter().map(|row| row.iter().filter(|&&taken| !taken).count()).sum()
    }

    /// Takes a seat. `false` if there's no such seat or it's already taken.
    pub fn take(&mut self, row: usize, col: usize) -> bool {
        match self.seats.get_mut(row).and_then(|r| r.get_mut(col)) {
            Some(seat) if !*seat => {
                *seat = true;
                true
            }
            _ => false,
        }
    }
}

/// A screening: film, hall, ticket price, and revenue.
#[derive(Debug)]
pub struct Show {
    title: String,
    time: String,
    hall: Hall,
    price: Money,
    revenue: Money,
}

impl Show {
    /// Starts building a show. It can't be built without a hall and a price.
    pub fn builder(title: &str) -> ShowBuilder {
        ShowBuilder {
            title: title.to_string(),
            time: String::from("00:00"),
            hall: None,
            price: None,
        }
    }

    /// The title of the film.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The hall, read-only.
    pub fn hall(&self) -> &Hall {
        &self.hall
    }

    /// The revenue of the show.
    pub fn revenue(&self) -> Money {
        self.revenue
    }

    /// Sells a ticket for a seat with a discount of `percent` percent and returns
    /// the price. `None` if the seat is taken or doesn't exist.
    pub fn sell(&mut self, row: usize, col: usize, percent: u8) -> Option<Money> {
        if !self.hall.take(row, col) {
            return None;
        }
        let paid = self.price.percent_off(percent);
        self.revenue = self.revenue.plus(paid);
        Some(paid)
    }

    /// A line for the program.
    pub fn summary(&self) -> String {
        format!("{} \"{}\", {}, ticket {}", self.time, self.title, self.hall.name(), self.price)
    }
}

/// A builder for a show: optional parameters are set in a chain of calls.
#[derive(Debug)]
pub struct ShowBuilder {
    title: String,
    time: String,
    hall: Option<Hall>,
    price: Option<Money>,
}

impl ShowBuilder {
    /// The start time, `00:00` by default.
    pub fn time(mut self, time: &str) -> ShowBuilder {
        self.time = time.to_string();
        self
    }

    /// The hall for the show.
    pub fn hall(mut self, hall: Hall) -> ShowBuilder {
        self.hall = Some(hall);
        self
    }

    /// The ticket price.
    pub fn price(mut self, price: Money) -> ShowBuilder {
        self.price = Some(price);
        self
    }

    /// The finished show, or `None` if the hall or the price isn't set.
    pub fn build(self) -> Option<Show> {
        Some(Show {
            title: self.title,
            time: self.time,
            hall: self.hall?,
            price: self.price?,
            revenue: Money::ZERO,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_displays_rubles_and_kopecks() {
        assert_eq!(Money::rubles(350).to_string(), "350,00 ₽");
        assert_eq!(Money::rubles(350).percent_off(15).to_string(), "297,50 ₽");
    }

    #[test]
    fn discount_rounds_down() {
        // 333.33 ₽ − 15% = 283.3305 ₽ → 283.33 ₽
        assert_eq!(Money(33_333).percent_off(15), Money(28_333));
        assert_eq!(Money::rubles(100).percent_off(200), Money::ZERO);
    }

    #[test]
    fn seat_is_sold_once() {
        let mut show = Show::builder("Stalker")
            .hall(Hall::new("Hall 1", 2, 3))
            .price(Money::rubles(400))
            .build()
            .expect("the hall and the price are set");
        assert_eq!(show.sell(0, 1, 0), Some(Money::rubles(400)));
        assert_eq!(show.sell(0, 1, 0), None);
        assert_eq!(show.sell(5, 0, 0), None);
        assert_eq!(show.sell(1, 2, 50), Some(Money::rubles(200)));
        assert_eq!(show.revenue(), Money::rubles(600));
        assert_eq!(show.hall().free_seats(), 4);
    }

    #[test]
    fn builder_needs_hall_and_price() {
        assert!(Show::builder("Brother").price(Money::rubles(300)).build().is_none());
        assert!(Show::builder("Brother").hall(Hall::new("Hall 2", 1, 1)).build().is_none());
    }
}
