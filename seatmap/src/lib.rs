//! A hall layout: a text plan → a seat map.
//!
//! The plan is one line per row: `.` is a free seat, `x` a taken one, a space an aisle.
//! Rows are numbered from 1, starting at the screen. Seats in a row are numbered from 1 on
//! the left; aisles don't count. A seat's label is "row-seat", for example `3-7`.
//!
//! The crate works without the standard library: all it needs is a heap (`alloc`). Printing
//! to a terminal is behind the `std` feature, which is on by default.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// A cell of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// A free seat.
    Free,
    /// A taken seat.
    Taken,
    /// An aisle.
    Aisle,
}

/// An error in parsing a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Row number, from 1; 0 means an error in the plan as a whole.
    pub row: usize,
    /// What's wrong.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.row == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "row {}: {}", self.row, self.message)
        }
    }
}

impl core::error::Error for ParseError {}

/// A hall.
#[derive(Debug, Clone)]
pub struct Layout {
    rows: Vec<Vec<Cell>>,
    // BTreeMap, not HashMap: it isn't in alloc, it needs a source of randomness from std.
    seats: BTreeMap<String, (usize, usize)>,
}

/// Parses a hall's plan. Blank lines at the start and at the end don't count as rows.
pub fn parse(text: &str) -> Result<Layout, ParseError> {
    let lines: Vec<&str> = text.trim_matches('\n').split('\n').collect();
    if lines.iter().all(|l| l.trim().is_empty()) {
        return Err(ParseError { row: 0, message: "empty plan".to_string() });
    }
    let mut rows = Vec::new();
    let mut seats = BTreeMap::new();
    for (r, line) in lines.iter().enumerate() {
        let line = line.trim_end_matches('\r');
        let mut cells = Vec::new();
        let mut number = 0;
        for (x, c) in line.chars().enumerate() {
            let cell = match c {
                '.' => Cell::Free,
                'x' => Cell::Taken,
                ' ' => Cell::Aisle,
                other => {
                    return Err(ParseError {
                        row: r + 1,
                        message: format!("unknown character {other:?} at position {}", x + 1),
                    });
                }
            };
            if cell != Cell::Aisle {
                number += 1;
                seats.insert(format!("{}-{}", r + 1, number), (r, x));
            }
            cells.push(cell);
        }
        if number == 0 {
            return Err(ParseError { row: r + 1, message: "no seats in the row".to_string() });
        }
        rows.push(cells);
    }
    Ok(Layout { rows, seats })
}

impl Layout {
    /// The number of free seats.
    pub fn free_count(&self) -> usize {
        self.rows.iter().flatten().filter(|c| **c == Cell::Free).count()
    }

    /// A seat's cell, by its "row-seat" label.
    pub fn cell(&self, label: &str) -> Option<Cell> {
        let &(r, x) = self.seats.get(label)?;
        Some(self.rows[r][x])
    }

    /// Takes a seat. `Ok(false)` means it was already taken.
    pub fn take(&mut self, label: &str) -> Result<bool, String> {
        let &(r, x) = self.seats.get(label).ok_or_else(|| format!("no seat {label}"))?;
        let was_free = self.rows[r][x] == Cell::Free;
        self.rows[r][x] = Cell::Taken;
        Ok(was_free)
    }

    /// The best free seat: the closest to the point halfway across the hall and two-thirds
    /// of the way back. Distance is ordinary, in a straight line; a cell is a square with
    /// side 1, and aisles take up space. When seats tie, the row closer to the screen wins,
    /// then the seat further left.
    pub fn best_free(&self) -> Option<String> {
        // We count in integers, with coordinates multiplied by 6: the center, (w - 1) / 2
        // and (n - 1) * 2 / 3, becomes an integer, and equal distances really are equal.
        // In f64 they could differ in the last bit, and then the winner wasn't the row the
        // contract calls for. We don't need the root: it doesn't change the order, and core
        // has no sqrt anyway.
        let width = self.rows.iter().map(Vec::len).max().unwrap_or(0) as i64;
        let cx6 = 3 * (width - 1);
        let cy6 = 4 * (self.rows.len() as i64 - 1);
        let mut best: Option<(i64, String)> = None;
        for (r, row) in self.rows.iter().enumerate() {
            let mut number = 0;
            for (x, cell) in row.iter().enumerate() {
                if *cell == Cell::Aisle {
                    continue;
                }
                number += 1;
                if *cell != Cell::Free {
                    continue;
                }
                let (dx, dy) = (6 * x as i64 - cx6, 6 * r as i64 - cy6);
                let d = dx * dx + dy * dy;
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, format!("{}-{}", r + 1, number)));
                }
            }
        }
        best.map(|(_, label)| label)
    }

    /// The plan back as text, one row per line.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for row in &self.rows {
            for cell in row {
                out.push(match cell {
                    Cell::Free => '.',
                    Cell::Taken => 'x',
                    Cell::Aisle => ' ',
                });
            }
            out.push('\n');
        }
        out
    }

    /// Prints the plan with row numbers, for debugging in a terminal.
    #[cfg(feature = "std")]
    pub fn print(&self) {
        for (r, line) in self.render().lines().enumerate() {
            std::println!("{:>3} |{line}|", r + 1);
        }
    }
}
