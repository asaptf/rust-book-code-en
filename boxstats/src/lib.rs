//! A box office's sales report for the day (Chapter 41).
//!
//! The log is text, one line per sale: `film;screening;seat;price;key`.

use std::collections::{HashMap, HashSet};

/// Totals for one film.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilmStat {
    pub film: String,
    pub tickets: u32,
    /// Revenue in kopecks.
    pub revenue: i64,
}

/// The report for the day.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// By revenue, descending; ties go by tickets, descending, then by name.
    pub films: Vec<FilmStat>,
    /// How many lines were skipped because their key had already been counted.
    pub duplicates: u32,
    /// Numbers of the malformed lines, starting from one.
    pub bad_lines: Vec<usize>,
}

/// Builds a report from a sales log.
///
/// Blank lines are skipped. A line is malformed if it doesn't have five fields, the
/// screening or seat isn't a number, the price isn't a whole non-negative number of
/// kopecks, or the film or key is empty. Fields are trimmed of whitespace. If a key was
/// already in a valid line, the line is a duplicate: only the first one is counted.
pub fn summarize(log: &str) -> Report {
    let mut films: Vec<FilmStat> = Vec::new();
    // Film name → index in `films`; keys and names are slices of `log`, no copies.
    let mut film_index: HashMap<&str, usize> = HashMap::new();
    let mut seen_keys: HashSet<&str> = HashSet::new();
    let mut report = Report::default();

    for (i, line) in log.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some(sale) = parse_line(line) else {
            report.bad_lines.push(i + 1);
            continue;
        };
        if !seen_keys.insert(sale.key) {
            report.duplicates += 1;
            continue;
        }
        let idx = *film_index.entry(sale.film).or_insert_with(|| {
            films.push(FilmStat { film: sale.film.to_string(), tickets: 0, revenue: 0 });
            films.len() - 1
        });
        films[idx].tickets += 1;
        films[idx].revenue += sale.price;
    }

    films.sort_unstable_by(|a, b| {
        b.revenue.cmp(&a.revenue).then(b.tickets.cmp(&a.tickets)).then_with(|| a.film.cmp(&b.film))
    });
    report.films = films;
    report
}

/// A valid log line; the fields are slices of the original line.
struct Sale<'a> {
    film: &'a str,
    price: i64,
    key: &'a str,
}

fn parse_line(line: &str) -> Option<Sale<'_>> {
    let mut fields = line.split(';').map(str::trim);
    let film = fields.next()?;
    let session = fields.next()?;
    let seat = fields.next()?;
    let price = fields.next()?;
    let key = fields.next()?;
    if fields.next().is_some() || film.is_empty() || key.is_empty() {
        return None;
    }
    session.parse::<u32>().ok()?;
    seat.parse::<u32>().ok()?;
    let price = price.parse::<i64>().ok().filter(|p| *p >= 0)?;
    Some(Sale { film, price, key })
}
