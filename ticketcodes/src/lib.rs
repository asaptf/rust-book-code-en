//! Issuing a day's tickets: each show has its own numbering, and each ticket has
//! a code that is checked at the door.
//!
//! The rule: a show's tickets are numbered from 1 in the order of sales. Whoever
//! bought earlier gets the lower number.

use std::collections::HashMap;

use rayon::prelude::*;

/// A sale from the box office log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sale {
    pub show: u32,
    pub customer: u32,
}

/// An issued ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub show: u32,
    pub customer: u32,
    pub number: u32,
    pub code: u64,
}

/// A ticket's code: `rounds` rounds of mixing the secret, the show, and the number.
/// The more rounds, the more expensive the code is to forge and the longer to compute.
pub fn stamp(secret: u64, show: u32, number: u32, rounds: u32) -> u64 {
    let mut x = secret ^ (u64::from(show) << 32 | u64::from(number));
    for _ in 0..rounds {
        // Steps from splitmix64.
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
    }
    x
}

/// Numbers in the order of sales: cheap, and strictly sequential.
fn numbers(sales: &[Sale]) -> Vec<u32> {
    let mut next: HashMap<u32, u32> = HashMap::new();
    sales
        .iter()
        .map(|sale| {
            let n = next.entry(sale.show).or_insert(0);
            *n += 1;
            *n
        })
        .collect()
}

/// The sequential version.
pub fn issue(sales: &[Sale], secret: u64, rounds: u32) -> Vec<Ticket> {
    sales
        .iter()
        .zip(numbers(sales))
        .map(|(sale, number)| Ticket {
            show: sale.show,
            customer: sale.customer,
            number,
            code: stamp(secret, sale.show, number, rounds),
        })
        .collect()
}

/// The parallel version: numbers sequentially, codes on all cores.
/// Rayon's `collect` preserves order, so the result is the same as from [`issue`].
pub fn issue_par(sales: &[Sale], secret: u64, rounds: u32) -> Vec<Ticket> {
    let numbers = numbers(sales);
    sales
        .par_iter()
        .zip(numbers.par_iter())
        .map(|(sale, &number)| Ticket {
            show: sale.show,
            customer: sale.customer,
            number,
            code: stamp(secret, sale.show, number, rounds),
        })
        .collect()
}
