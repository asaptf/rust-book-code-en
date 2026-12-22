//! Seating a group of moviegoers in a hall.

use std::cmp::Reverse;

/// A seat in the hall. Rows and seats are numbered from one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seat {
    pub row: usize,
    pub number: usize,
}

/// A hall: a rectangle of rows where every seat is either free or taken.
#[derive(Debug, Clone)]
pub struct Hall {
    taken: Vec<Vec<bool>>,
}

impl Hall {
    /// An empty hall of `rows` rows with `seats` seats each.
    pub fn new(rows: usize, seats: usize) -> Hall {
        Hall { taken: vec![vec![false; seats]; rows] }
    }

    /// Marks a seat as taken. Seats outside the hall are ignored.
    pub fn take(&mut self, seat: Seat) {
        if let Some(cell) = self.cell_mut(seat) {
            *cell = true;
        }
    }

    /// Whether the seat is free. A seat outside the hall isn't free.
    pub fn is_free(&self, seat: Seat) -> bool {
        seat.row >= 1
            && seat.number >= 1
            && self.taken.get(seat.row - 1).and_then(|row| row.get(seat.number - 1)) == Some(&false)
    }

    pub fn rows(&self) -> usize {
        self.taken.len()
    }

    pub fn seats_per_row(&self) -> usize {
        self.taken.first().map_or(0, Vec::len)
    }

    fn cell_mut(&mut self, seat: Seat) -> Option<&mut bool> {
        let row = self.taken.get_mut(seat.row.checked_sub(1)?)?;
        row.get_mut(seat.number.checked_sub(1)?)
    }
}

/// Finds `size` adjacent seats in one row for a group.
///
/// Rules, in order of importance:
/// 1. All the seats are in one row, side by side.
/// 2. Seating the group doesn't leave a single empty seat in the row that wasn't there
///    before: nobody will buy a seat like that later.
/// 3. The row closest to the middle; of two equally close, the one farther from the screen.
/// 4. Within the row, the block closest to the center; of two equally close, the left one.
///
/// `None` if the group can't be seated.
pub fn allocate(hall: &Hall, size: usize) -> Option<Vec<Seat>> {
    let (rows, seats) = (hall.rows(), hall.seats_per_row());
    if size == 0 || size > seats {
        return None;
    }
    let block = |row: usize, first: usize| -> Vec<Seat> {
        (first..first + size).map(|number| Seat { row, number }).collect()
    };
    (1..=rows)
        .flat_map(|row| (1..=seats - size + 1).map(move |first| (row, first)))
        .filter(|&(row, first)| {
            let candidate = block(row, first);
            candidate.iter().all(|&seat| hall.is_free(seat)) && !leaves_orphan(hall, &candidate)
        })
        .min_by_key(|&(row, first)| {
            (
                // Doubled distances, so that a middle between two rows is a whole number.
                (2 * row).abs_diff(rows + 1),
                Reverse(row),
                (2 * first + size - 1).abs_diff(seats + 1),
                first,
            )
        })
        .map(|(row, first)| block(row, first))
}

/// Whether the block leaves a new single empty seat to its left or right.
fn leaves_orphan(hall: &Hall, block: &[Seat]) -> bool {
    let (Some(first), Some(last)) = (block.first(), block.last()) else {
        return false;
    };
    let row = first.row;
    let free = |number: usize| number >= 1 && hall.is_free(Seat { row, number });
    let left_orphan = first.number >= 2 && free(first.number - 1) && !free(first.number - 2);
    let right_orphan = free(last.number + 1) && !free(last.number + 2);
    left_orphan || right_orphan
}
