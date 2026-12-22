#![no_main]

use libfuzzer_sys::fuzz_target;
use seatspec::{MAX_NUMBER, MAX_SEATS, parse};

fuzz_target!(|spec: &str| {
    // No input may cause a crash; and if the list has been parsed, it must
    // keep the promises made in the documentation.
    if let Ok(seats) = parse(spec) {
        assert!(!seats.is_empty() && seats.len() <= MAX_SEATS);
        assert!(seats.iter().all(|s| (1..=MAX_NUMBER).contains(&s.number)));
    }
});
