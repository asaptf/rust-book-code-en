//! A mixed box office receipt: tickets, snacks, and coupons in one list.

use std::fmt;

/// Money in kopecks; can be negative (a coupon discount).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(i64);

impl Money {
    /// A whole number of rubles.
    pub fn rubles(rubles: i32) -> Money {
        Money(i64::from(rubles) * 100)
    }

    /// The sum of two amounts.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        write!(f, "{sign}{},{:02} ₽", abs / 100, abs % 100)
    }
}

/// A receipt item.
pub trait Item {
    /// The price of the item; negative for a coupon.
    fn price(&self) -> Money;

    /// The name to print on the receipt.
    fn label(&self) -> String;
}

/// A ticket for a screening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub film: String,
    pub price: Money,
}

impl Item for Ticket {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        format!("ticket \"{}\"", self.film)
    }
}

/// Something from the concession stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snack {
    pub name: String,
    pub price: Money,
}

impl Item for Snack {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        self.name.clone()
    }
}

/// A coupon for a fixed discount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coupon {
    pub code: String,
    pub discount: Money,
}

impl Item for Coupon {
    fn price(&self) -> Money {
        Money(-self.discount.0)
    }

    fn label(&self) -> String {
        format!("coupon {}", self.code)
    }
}

/// A receipt made of items of different types.
#[derive(Default)]
pub struct Receipt {
    items: Vec<Box<dyn Item>>,
}

impl Receipt {
    /// Adds an item of any type that implements [`Item`].
    pub fn add(&mut self, item: impl Item + 'static) -> &mut Receipt {
        self.items.push(Box::new(item));
        self
    }

    /// The receipt total.
    pub fn total(&self) -> Money {
        self.items.iter().fold(Money::default(), |sum, item| sum.plus(item.price()))
    }

    /// The whole receipt: a line per item and the total.
    pub fn render(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{:<24}{:>12}\n", item.label(), item.price().to_string()));
        }
        text.push_str(&format!("{:<24}{:>12}", "total", self.total().to_string()));
        text
    }
}

/// The same item, but as an enum: the set of variants is closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Ticket(Ticket),
    Snack(Snack),
    Coupon(Coupon),
}

impl Item for Line {
    fn price(&self) -> Money {
        match self {
            Line::Ticket(t) => t.price(),
            Line::Snack(s) => s.price(),
            Line::Coupon(c) => c.price(),
        }
    }

    fn label(&self) -> String {
        match self {
            Line::Ticket(t) => t.label(),
            Line::Snack(s) => s.label(),
            Line::Coupon(c) => c.label(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn popcorn() -> Snack {
        Snack { name: "popcorn".to_string(), price: Money::rubles(260) }
    }

    #[test]
    fn mixed_receipt_sums_all_items() {
        let mut receipt = Receipt::default();
        receipt
            .add(Ticket { film: "Stalker".to_string(), price: Money::rubles(400) })
            .add(popcorn())
            .add(Coupon { code: "CINEMA100".to_string(), discount: Money::rubles(100) });
        assert_eq!(receipt.total(), Money::rubles(560));
    }

    #[test]
    fn enum_and_trait_object_agree() {
        let lines = [
            Line::Snack(popcorn()),
            Line::Coupon(Coupon { code: "A".to_string(), discount: Money::rubles(60) }),
        ];
        let mut receipt = Receipt::default();
        for line in lines.clone() {
            receipt.add(line);
        }
        let by_enum = lines.iter().fold(Money::default(), |sum, l| sum.plus(l.price()));
        assert_eq!(receipt.total(), by_enum);
        assert_eq!(format!("{}", Money::rubles(-60)), "-60,00 ₽");
    }
}
