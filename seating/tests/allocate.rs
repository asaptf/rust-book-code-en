//! Seating rules. These tests were written before the implementation.

use seating::{Hall, Seat, allocate};

fn seats(row: usize, numbers: std::ops::RangeInclusive<usize>) -> Vec<Seat> {
    numbers.map(|number| Seat { row, number }).collect()
}

#[test]
fn empty_hall_puts_the_group_in_the_middle() {
    let hall = Hall::new(5, 10);
    assert_eq!(allocate(&hall, 2), Some(seats(3, 5..=6)));
}

#[test]
fn odd_group_in_even_row_leans_left() {
    let hall = Hall::new(5, 10);
    assert_eq!(allocate(&hall, 3), Some(seats(3, 4..=6)));
}

#[test]
fn even_number_of_rows_prefers_the_farther_of_two_middle_rows() {
    let hall = Hall::new(4, 10);
    assert_eq!(allocate(&hall, 2), Some(seats(3, 5..=6)));
}

#[test]
fn taken_middle_moves_the_group_aside_in_the_same_row() {
    let mut hall = Hall::new(5, 10);
    for number in 4..=7 {
        hall.take(Seat { row: 3, number });
    }
    // 1–3 and 8–10 are free, both blocks equally far from the center: we take the left one.
    assert_eq!(allocate(&hall, 3), Some(seats(3, 1..=3)));
}

#[test]
fn a_better_row_is_skipped_rather_than_leaving_a_single_seat() {
    let mut hall = Hall::new(5, 10);
    for number in 4..=7 {
        hall.take(Seat { row: 3, number });
    }
    // Two people in row three would leave seat 1, 3, 8, or 10 on its own.
    assert_eq!(allocate(&hall, 2), Some(seats(4, 5..=6)));
}

#[test]
fn never_leaves_a_single_empty_seat() {
    let mut hall = Hall::new(1, 6);
    hall.take(Seat { row: 1, number: 1 });
    // Seats 2–6 are free. A group of four in 2–5 would leave seat 6 on its own,
    // in 3–6 it would be seat 2. They can't be seated, though there are enough seats.
    assert_eq!(allocate(&hall, 4), None);
}

#[test]
fn an_already_single_seat_does_not_block_the_row() {
    let mut hall = Hall::new(1, 5);
    hall.take(Seat { row: 1, number: 2 });
    // Seat 1 is on its own even without us. The group of three takes 3–5.
    assert_eq!(allocate(&hall, 3), Some(seats(1, 3..=5)));
}

#[test]
fn group_larger_than_a_row_or_empty_is_not_seated() {
    let hall = Hall::new(5, 10);
    assert_eq!(allocate(&hall, 11), None);
    assert_eq!(allocate(&hall, 0), None);
}

#[test]
fn full_middle_row_sends_the_group_one_row_back() {
    let mut hall = Hall::new(5, 10);
    for number in 1..=10 {
        hall.take(Seat { row: 3, number });
    }
    assert_eq!(allocate(&hall, 2), Some(seats(4, 5..=6)));
}

#[test]
fn rule_two_wins_even_when_it_keeps_a_lone_viewer_out() {
    // A consequence of rule 2, found by comparison on random halls: in a row of two seats
    // a lone viewer would leave the seat next to them single. Seating them or not is up to
    // the box office, not the implementation. While the rule stands, this test pins it down.
    let hall = Hall::new(3, 2);
    assert_eq!(allocate(&hall, 1), None);
}
