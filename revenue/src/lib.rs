//! A movie theater's revenue: sales, scheduled screenings, and two ways to add up numbers.

/// A sale: how many seats for a film were bought, and at what price (in kopecks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub film: String,
    pub seats: u32,
    pub price: u32,
}

impl Sale {
    /// The amount of the sale in kopecks.
    pub fn amount(&self) -> u64 {
        u64::from(self.seats) * u64::from(self.price)
    }
}

/// The sum of prices with an index loop, as in C.
#[expect(clippy::needless_range_loop, reason = "compared with an iterator in Chapter 18")]
#[inline(never)]
pub fn sum_loop(prices: &[u32]) -> u64 {
    let mut total = 0;
    for i in 0..prices.len() {
        total += u64::from(prices[i]);
    }
    total
}

/// The same sum with an iterator.
#[inline(never)]
pub fn sum_iter(prices: &[u32]) -> u64 {
    prices.iter().map(|&p| u64::from(p)).sum()
}

/// Revenue for one film: only the sales with this title.
pub fn film_revenue(sales: &[Sale], film: &str) -> u64 {
    sales.iter().filter(|s| s.film == film).map(Sale::amount).sum()
}

/// A discounted price: the closure remembers the percentage.
pub fn discount(percent: u32) -> impl Fn(u32) -> u32 {
    move |price| price - price * percent / 100
}

/// Screening times: `first` through `last` by `step`, in minutes since midnight.
#[derive(Debug, Clone)]
pub struct Showtimes {
    next: u32,
    last: u32,
    step: u32,
}

impl Showtimes {
    pub fn new(first: u32, last: u32, step: u32) -> Showtimes {
        Showtimes { next: first, last, step: step.max(1) }
    }
}

impl Iterator for Showtimes {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.next > self.last {
            return None;
        }
        let current = self.next;
        match current.checked_add(self.step) {
            Some(next) => self.next = next,
            // The next screening doesn't fit in u32: close the range.
            None => self.last = current - 1,
        }
        Some(current)
    }
}

/// "10:05" from 605 minutes.
pub fn clock(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_and_iterator_agree() {
        let prices = [40_000, 34_000, u32::MAX, 0];
        assert_eq!(sum_loop(&prices), sum_iter(&prices));
        assert_eq!(sum_iter(&[]), 0);
    }

    #[test]
    fn showtimes_stop_at_last() {
        let times: Vec<String> = Showtimes::new(600, 900, 135).map(clock).collect();
        assert_eq!(times, ["10:00", "12:15", "14:30"]);
        assert_eq!(Showtimes::new(600, 600, 0).count(), 1);
        assert_eq!(Showtimes::new(u32::MAX - 10, u32::MAX, 7).count(), 2);
    }

    #[test]
    fn discount_keeps_percent() {
        let student = discount(15);
        assert_eq!(student(40_000), 34_000);
        assert_eq!(student(100), 85);
    }
}
