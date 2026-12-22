//! Movie tickets: parsing box office lines, formatting prices, paths to receipts.

use std::path::{Path, PathBuf};

/// A ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    /// The film.
    pub film: String,
    /// The row, from 1.
    pub row: u32,
    /// The seat, from 1.
    pub seat: u32,
    /// The price in kopecks.
    pub price: u64,
}

/// A price in kopecks → a string for the receipt.
///
/// ```
/// assert_eq!(ticketfmt::format_price(45050), "450,50 ₽");
/// assert_eq!(ticketfmt::format_price(700), "7,00 ₽");
/// ```
pub fn format_price(kopecks: u64) -> String {
    format!("{},{:02} ₽", kopecks / 100, kopecks % 100)
}

/// Parses a box office line, "film;row;seat;price". `None` means the line is corrupted.
pub fn parse_line(line: &str) -> Option<Ticket> {
    let mut fields = line.split(';').map(str::trim);
    let film = fields.next()?.to_string();
    let row = fields.next()?.parse().ok()?;
    let seat = fields.next()?.parse().ok()?;
    let price = fields.next()?.parse().ok()?;
    // An empty field after the last `;` is fine: the box office sometimes adds one.
    // An `if let … && …` chain is handier but came in Rust 1.88; rust-version is 1.85.
    if fields.next().is_some_and(|extra| !extra.is_empty()) {
        return None;
    }
    if film.is_empty() || row == 0 || seat == 0 {
        return None;
    }
    Some(Ticket { film, row, seat, price })
}

/// The ticket line for printing.
pub fn render(ticket: &Ticket) -> String {
    format!(
        "{} · row {} seat {} · {}",
        ticket.film,
        ticket.row,
        ticket.seat,
        format_price(ticket.price)
    )
}

/// The receipt file name for a sale number. Windows forbids a colon in a file name,
/// so there a number like `2026-12-19:17` is written with a hyphen.
///
/// The Windows branch is chosen with `cfg!(windows)`, not `#[cfg(windows)]`: that way both
/// branches are compiled and tested on any OS (chapter 45).
fn receipt_file_name(sale_id: &str, windows: bool) -> String {
    if windows { format!("{}.txt", sale_id.replace(':', "-")) } else { format!("{sale_id}.txt") }
}

/// The path to the receipt file: a directory and a sale number.
pub fn receipt_path(dir: &Path, sale_id: &str) -> PathBuf {
    dir.join(receipt_file_name(sale_id, cfg!(windows)))
}

/// Export to CSV for accounting.
#[cfg(feature = "csv")]
pub mod csv {
    use super::Ticket;

    /// A CSV line: film in quotes, inner quotes doubled; the price in rubles with a point.
    pub fn to_csv(ticket: &Ticket) -> String {
        format!(
            "\"{}\",{},{},{}.{:02}",
            ticket.film.replace('"', "\"\""),
            ticket.row,
            ticket.seat,
            ticket.price / 100,
            ticket.price % 100
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn quotes_are_doubled() {
            let t = Ticket { film: "He said \"no\"".into(), row: 3, seat: 7, price: 45050 };
            assert_eq!(to_csv(&t), "\"He said \"\"no\"\"\",3,7,450.50");
        }

        #[test]
        fn whole_rubles() {
            let t = Ticket { film: "Stalker".into(), row: 1, seat: 1, price: 700 };
            assert_eq!(to_csv(&t), "\"Stalker\",1,1,7.00");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_file_name_for_both_systems() {
        assert_eq!(receipt_file_name("2026-12-19:17", true), "2026-12-19-17.txt");
        assert_eq!(receipt_file_name("2026-12-19:17", false), "2026-12-19:17.txt");
    }

    #[test]
    fn receipt_path_keeps_directory() {
        let path = receipt_path(Path::new("receipts"), "2026-12-19:17");
        assert!(path.starts_with("receipts"));
        assert!(path.to_string_lossy().ends_with(".txt"));
    }
}
