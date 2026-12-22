//! Seating a party in a movie theater. A hall is a rectangle of seats,
//! `true` means "the seat is taken". First we try to seat everyone together,
//! in the rows closest to the center; if that fails, we split the party up.

/// Rows in the hall.
pub const ROWS: usize = 5;
/// Seats in a row.
pub const COLS: usize = 8;

/// A hall: `hall[row][col]`, rows and seats are counted from zero.
pub type Hall = [[bool; COLS]; ROWS];

/// Several seats side by side: the row, the first seat, and how many seats.
pub type Block = (usize, usize, usize);

/// The order in which we pick rows: from the center one to the edges.
/// For five rows it's 2, 3, 1, 4, 0.
pub fn row_order(rows: usize) -> Vec<usize> {
    let mut order = Vec::with_capacity(rows);
    if rows == 0 {
        return order;
    }
    let center = (rows - 1) / 2;
    order.push(center);

    let mut step = 1;
    while order.len() < rows {
        if center + step < rows {
            order.push(center + step);
        }
        if step <= center {
            order.push(center - step);
        }
        step += 1;
    }
    order
}

/// Looks for `n` free seats side by side, going through rows from the center outward.
/// Returns the row and the number of the first seat, or `None` if there are no such seats.
pub fn find_block(hall: Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 || n > COLS {
        return None;
    }
    for row in row_order(ROWS) {
        let mut free_in_a_row = 0;
        for (col, taken) in hall[row].into_iter().enumerate() {
            if taken {
                free_in_a_row = 0;
                continue;
            }
            free_in_a_row += 1;
            if free_in_a_row == n {
                return Some((row, col + 1 - n));
            }
        }
    }
    None
}

/// Seats a party of `n` people. If they don't all fit side by side, splits
/// the party: each time it takes the longest free stretch of a row.
///
/// Returns the new hall and the blocks taken. If there are fewer seats than people,
/// returns `None`, and the original hall stays as it was.
pub fn seat_group(hall: Hall, n: usize) -> Option<(Hall, Vec<Block>)> {
    let mut hall = hall;
    let mut blocks = Vec::new();
    let mut left = n;

    while left > 0 {
        let mut size = left.min(COLS);
        let (row, start) = loop {
            if size == 0 {
                return None; // no free seats left
            }
            if let Some(found) = find_block(hall, size) {
                break found;
            }
            size -= 1;
        };

        for seat in hall[row].iter_mut().skip(start).take(size) {
            *seat = true;
        }
        blocks.push((row, start, size));
        left -= size;
    }
    Some((hall, blocks))
}

/// The price of a seat in kopecks: the two rows nearest the screen are cheaper.
pub fn seat_price(row: usize) -> u64 {
    if row < 2 { 35_000 } else { 50_000 }
}

/// What all the seats in the blocks cost, in kopecks. `None` if the sum
/// doesn't fit in a `u64` (that won't happen in this hall, but the function
/// doesn't know that).
pub fn total_price(blocks: &[Block]) -> Option<u64> {
    let mut total: u64 = 0;
    for &(row, _, size) in blocks {
        let seats = u64::try_from(size).ok()?;
        total = total.checked_add(seat_price(row).checked_mul(seats)?)?;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: Hall = [[false; COLS]; ROWS];

    fn taken_seats(hall: Hall) -> usize {
        let mut count = 0;
        for row in hall {
            for taken in row {
                if taken {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn rows_go_from_center_to_edges() {
        assert_eq!(row_order(5), vec![2, 3, 1, 4, 0]);
        assert_eq!(row_order(4), vec![1, 2, 0, 3]);
        assert_eq!(row_order(1), vec![0]);
        assert_eq!(row_order(0), Vec::<usize>::new());
    }

    #[test]
    fn every_row_appears_exactly_once() {
        for rows in 0..=50 {
            let mut order = row_order(rows);
            order.sort_unstable();
            let expected: Vec<usize> = (0..rows).collect();
            assert_eq!(order, expected, "rows = {rows}");
        }
    }

    #[test]
    fn empty_hall_seats_in_center_row() {
        assert_eq!(find_block(EMPTY, 3), Some((2, 0)));
    }

    #[test]
    fn impossible_sizes_find_nothing() {
        assert_eq!(find_block(EMPTY, 0), None);
        assert_eq!(find_block(EMPTY, COLS + 1), None);
    }

    #[test]
    fn block_skips_taken_seats() {
        let mut hall = EMPTY;
        hall[2][3] = true; // in the center row, 0..3 and 4..8 are free
        assert_eq!(find_block(hall, 4), Some((2, 4)));
        assert_eq!(find_block(hall, 5), Some((3, 0)));
    }

    #[test]
    fn whole_row_fits_exactly() {
        assert_eq!(find_block(EMPTY, COLS), Some((2, 0)));
    }

    #[test]
    fn group_sits_together_when_possible() {
        let (hall, blocks) = seat_group(EMPTY, 4).unwrap();
        assert_eq!(blocks, vec![(2, 0, 4)]);
        assert_eq!(taken_seats(hall), 4);
    }

    #[test]
    fn big_group_is_split() {
        let (hall, blocks) = seat_group(EMPTY, COLS + 3).unwrap();
        assert_eq!(blocks, vec![(2, 0, COLS), (3, 0, 3)]);
        assert_eq!(taken_seats(hall), COLS + 3);
    }

    #[test]
    fn nobody_is_seated_twice() {
        let mut hall = EMPTY;
        hall[2][1] = true;
        hall[3][6] = true;
        for n in 1..=ROWS * COLS - 2 {
            let (after, _) = seat_group(hall, n).unwrap();
            assert_eq!(taken_seats(after), 2 + n, "n = {n}");
        }
    }

    #[test]
    fn full_hall_leaves_original_untouched() {
        let mut hall = EMPTY;
        hall[0][0] = true;
        assert_eq!(seat_group(hall, ROWS * COLS), None);
        assert_eq!(taken_seats(hall), 1);
    }

    #[test]
    fn prices_depend_on_row() {
        assert_eq!(seat_price(0), 35_000);
        assert_eq!(seat_price(2), 50_000);
        assert_eq!(total_price(&[(1, 0, 2), (2, 4, 3)]), Some(2 * 35_000 + 3 * 50_000));
        assert_eq!(total_price(&[]), Some(0));
    }
}
