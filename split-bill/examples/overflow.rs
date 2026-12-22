//! Overflowing an i32: a panic in a debug build, a silent wraparound in release.
//!
//! cargo run -p split-bill --example overflow
//! cargo run -p split-bill --example overflow --release

fn main() {
    // Payments in kopecks: 15 and 7 million rubles. They are strings so that the compiler
    // doesn't work out the sum in advance and catch the overflow itself.
    let payments = ["1500000000", "700000000"];

    let mut total: i32 = 0;
    for p in payments {
        let amount: i32 = p.parse().unwrap_or(0);
        total += amount;
    }
    println!("total: {total} kopecks");
}
