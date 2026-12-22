//! A box office with several halls. A hall is a `Vec` of rows, a row is a `Vec`
//! of seats, `true` means "the seat is taken". Unlike in chapter 7, the functions don't
//! take ownership of the hall: they read through `&Hall` and change through `&mut Hall`.

/// A hall: `hall[row][col]`, rows and seats are counted from zero.
pub type Hall = Vec<Vec<bool>>;

/// Several seats side by side: the row, the first seat, and how many seats.
pub type Block = (usize, usize, usize);

/// An empty hall with `rows` rows of `cols` seats.
pub fn empty_hall(rows: usize, cols: usize) -> Hall {
    vec![vec![false; cols]; rows]
}

/// The order in which we pick rows: from the center one to the edges.
fn row_order(rows: usize) -> Vec<usize> {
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

/// How many free seats the hall has.
pub fn free_seats(hall: &Hall) -> usize {
    let mut count = 0;
    for row in hall {
        for &taken in row {
            if !taken {
                count += 1;
            }
        }
    }
    count
}

/// Looks for `n` free seats side by side, going through rows from the center outward.
pub fn find_block(hall: &Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 {
        return None;
    }
    for row in row_order(hall.len()) {
        let mut free_in_a_row = 0;
        for (col, &taken) in hall[row].iter().enumerate() {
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

/// Seats a party of `n` people right in the hall it's given: together if possible,
/// otherwise in pieces. Returns the blocks taken. If there aren't enough seats,
/// returns `None`, and the hall doesn't change.
pub fn seat_group(hall: &mut Hall, n: usize) -> Option<Vec<Block>> {
    if n == 0 || free_seats(hall) < n {
        return None;
    }
    let mut blocks = Vec::new();
    let mut left = n;
    while left > 0 {
        let mut size = left;
        let (row, start) = loop {
            if let Some(found) = find_block(hall, size) {
                break found;
            }
            // There are at least `left` free seats, so a block of one seat
            // can always be found, and `size` never gets to zero.
            size -= 1;
        };
        for seat in hall[row].iter_mut().skip(start).take(size) {
            *seat = true;
        }
        blocks.push((row, start, size));
        left -= size;
    }
    Some(blocks)
}

/// The hall's taken seats, grouped into blocks: we treat several taken seats
/// side by side in one row as one party.
pub fn taken_blocks(hall: &Hall) -> Vec<Block> {
    let mut blocks = Vec::new();
    for (row, seats) in hall.iter().enumerate() {
        let mut start = 0;
        let mut size = 0;
        for (col, &taken) in seats.iter().enumerate() {
            if taken {
                if size == 0 {
                    start = col;
                }
                size += 1;
            } else if size > 0 {
                blocks.push((row, start, size));
                size = 0;
            }
        }
        if size > 0 {
            blocks.push((row, start, size));
        }
    }
    blocks
}

/// The hall with the most free seats. Returns a reference to a hall inside
/// `halls`: there's no reason to copy it.
pub fn emptiest(halls: &[Hall]) -> Option<&Hall> {
    let mut best: Option<&Hall> = None;
    for hall in halls {
        match best {
            Some(b) if free_seats(b) >= free_seats(hall) => {}
            _ => best = Some(hall),
        }
    }
    best
}

/// Hall `from` is being closed: we move all of its people to hall `to`, each
/// party (a block of taken seats side by side) together if possible.
///
/// Returns the new seats in hall `to`. If the hall numbers are wrong or there aren't
/// enough seats, returns `None`, and both halls stay as they were.
pub fn transfer(halls: &mut [Hall], from: usize, to: usize) -> Option<Vec<Block>> {
    if from == to || from >= halls.len() || to >= halls.len() {
        return None;
    }

    // Step 1: we only read the halls. The shared references live until the end of the step.
    let groups = taken_blocks(&halls[from]);
    let total: usize = groups.iter().map(|&(_, _, size)| size).sum();
    if free_seats(&halls[to]) < total {
        return None;
    }

    // Step 2: we change hall `to`. The only mutable reference is to it.
    let mut seated = Vec::new();
    for (_, _, size) in groups {
        seated.extend(seat_group(&mut halls[to], size)?);
    }

    // Step 3: we clear hall `from`. By now the reference to `to` is no longer needed.
    for row in &mut halls[from] {
        for seat in row.iter_mut() {
            *seat = false;
        }
    }
    Some(seated)
}

/// The seating chart: `x` is taken, `.` is free.
pub fn render(hall: &Hall) -> String {
    let mut out = String::new();
    for row in hall {
        for &taken in row {
            out.push(if taken { 'x' } else { '.' });
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken_seats(hall: &Hall) -> usize {
        let total: usize = hall.iter().map(Vec::len).sum();
        total - free_seats(hall)
    }

    #[test]
    fn group_is_seated_in_place() {
        let mut hall = empty_hall(5, 8);
        assert_eq!(seat_group(&mut hall, 4), Some(vec![(2, 0, 4)]));
        assert_eq!(seat_group(&mut hall, 4), Some(vec![(2, 4, 4)]));
        assert_eq!(taken_seats(&hall), 8);
    }

    #[test]
    fn failed_seating_changes_nothing() {
        let mut hall = empty_hall(2, 3);
        hall[0][1] = true;
        let before = hall.clone(); // a copy just for the comparison in the test
        assert_eq!(seat_group(&mut hall, 6), None);
        assert_eq!(hall, before);
    }

    #[test]
    fn blocks_of_taken_seats() {
        let mut hall = empty_hall(2, 6);
        hall[0][0] = true;
        hall[0][1] = true;
        hall[0][3] = true;
        hall[1][4] = true;
        hall[1][5] = true;
        assert_eq!(taken_blocks(&hall), vec![(0, 0, 2), (0, 3, 1), (1, 4, 2)]);
    }

    #[test]
    fn emptiest_hall_is_found_by_reference() {
        let mut halls = vec![empty_hall(2, 2), empty_hall(3, 3), empty_hall(1, 1)];
        assert_eq!(emptiest(&halls), Some(&halls[1]));
        seat_group(&mut halls[1], 8);
        assert_eq!(emptiest(&halls), Some(&halls[0]));
        assert_eq!(emptiest(&[]), None);
    }

    #[test]
    fn transfer_moves_everyone() {
        let mut halls = vec![empty_hall(3, 4), empty_hall(5, 8)];
        seat_group(&mut halls[0], 3);
        seat_group(&mut halls[0], 4);
        let seated = transfer(&mut halls, 0, 1).unwrap();
        assert_eq!(seated, vec![(2, 0, 3), (2, 3, 4)]);
        assert_eq!(taken_seats(&halls[0]), 0);
        assert_eq!(taken_seats(&halls[1]), 7);
    }

    #[test]
    fn transfer_without_room_changes_nothing() {
        let mut halls = vec![empty_hall(2, 4), empty_hall(1, 4)];
        seat_group(&mut halls[0], 6);
        let before = halls.clone();
        assert_eq!(transfer(&mut halls, 0, 1), None);
        assert_eq!(halls, before);
    }

    #[test]
    fn transfer_rejects_bad_hall_numbers() {
        let mut halls = vec![empty_hall(1, 1), empty_hall(1, 1)];
        assert_eq!(transfer(&mut halls, 0, 0), None);
        assert_eq!(transfer(&mut halls, 0, 2), None);
        assert_eq!(transfer(&mut halls, 5, 1), None);
    }
}
