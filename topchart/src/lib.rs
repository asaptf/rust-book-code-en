//! A box office chart: which films took in the most money in a day.
//!
//! The sales log is text, one line per ticket sold: `time;film;price`, for example
//! `18:20;Dune;450`. Lines without exactly three fields, with an empty title, or with a
//! price that isn't a number are skipped: several box offices write to the log, and a
//! broken line mustn't bring the report down. Titles are trimmed before they are compared.

use std::collections::HashMap;

/// The top `n` films by revenue, highest first; if revenue is equal, by title in the order
/// of Rust strings (`str::cmp`). Revenue is added with saturation: it never goes above
/// `u64::MAX`.
///
/// ```
/// let log = "18:20;Dune;450\n18:25;Hit;300\n18:30; Dune ;450\ngarbage\n";
/// assert_eq!(topchart::top_films(log, 5), [("Dune".to_string(), 900), ("Hit".to_string(), 300)]);
/// ```
pub fn top_films(log: &str, n: usize) -> Vec<(String, u64)> {
    // The keys are slices of the log: while we're counting, no string is copied.
    let mut totals: HashMap<&str, u64> = HashMap::new();
    for line in log.lines() {
        let mut fields = line.split(';');
        let (Some(_), Some(film), Some(price), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let film = film.trim();
        if film.is_empty() {
            continue;
        }
        let Ok(price) = price.trim().parse::<u64>() else {
            continue;
        };
        let total = totals.entry(film).or_insert(0);
        *total = total.saturating_add(price);
    }
    let mut top: Vec<(String, u64)> =
        totals.into_iter().map(|(film, total)| (film.to_string(), total)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(log: &str, n: usize) -> Vec<(String, u64)> {
        top_films(log, n)
    }

    #[test]
    fn sums_by_film_and_sorts_by_revenue_then_name() {
        let log = "10:00;Brother;300\n10:05;Dune;450\n10:10;Avatar;450\n10:15;Brother;300\n";
        assert_eq!(
            top(log, 10),
            [("Brother".into(), 600), ("Avatar".into(), 450), ("Dune".into(), 450)]
        );
        assert_eq!(top(log, 1), [("Brother".into(), 600)]);
        assert_eq!(top(log, 0), []);
    }

    #[test]
    fn skips_broken_lines() {
        let log =
            "10:00;Dune\n10:00;Dune;300;extra\n10:00; ;300\n10:00;Dune;hundred\n\n10:00;Dune;-5\n";
        assert_eq!(top(log, 10), []);
    }

    #[test]
    fn trims_names_and_prices_and_saturates() {
        let log = format!("1; Brother ; 300 \r\n2;Brother;{}\n", u64::MAX);
        assert_eq!(top(&log, 10), [("Brother".into(), u64::MAX)]);
    }

    /// `trim` trims any Unicode whitespace, not just ASCII. This test was added when
    /// coverage was already 100% (Chapter 27).
    #[test]
    fn trims_unicode_spaces_too() {
        assert_eq!(top("1;\u{a0}Dune\u{2003};300\n2;Dune;300\n", 10), [("Dune".into(), 600)]);
    }
}
