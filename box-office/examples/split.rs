//! Two mutable references to different halls in one array.
//!
//! To run it: `cargo run -p box-office --example split`.

use box_office::{empty_hall, render, seat_group};

fn main() {
    let mut halls = [empty_hall(2, 4), empty_hall(2, 6)];

    // split_at_mut(1) divides the halls into two non-overlapping slices:
    // [0..1) and [1..2). The method itself guarantees that they don't overlap,
    // and the compiler trusts its signature.
    let (left, right) = halls.split_at_mut(1);
    let small = &mut left[0];
    let big = &mut right[0];

    seat_group(small, 3);
    seat_group(big, 5);

    for (i, hall) in halls.iter().enumerate() {
        print!("hall {}\n{}", i + 1, render(hall));
    }
}
