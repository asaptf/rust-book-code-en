//! `cargo bench -p topchart`. The logs are built deterministically, without a random number
//! generator from an external crate, so that measurements repeat from run to run.

fn main() {
    divan::main();
}

/// A log of `sales` lines for `films` films. A simple linear congruential generator:
/// what we need is variety, not randomness.
fn log(sales: usize, films: usize) -> String {
    let mut state: u64 = 42;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    let mut out = String::new();
    for i in 0..sales {
        let film = next() as usize % films;
        let price = 200 + next() % 10 * 50;
        out.push_str(&format!(
            "{:02}:{:02};Motion picture number {film};{price}\n",
            i / 60 % 24,
            i % 60
        ));
    }
    out
}

/// An ordinary day: a hundred thousand tickets for twenty films.
#[divan::bench]
fn day(bencher: divan::Bencher) {
    let log = log(100_000, 20);
    bencher.bench(|| topchart::top_films(divan::black_box(&log), 10));
}

/// A festival: the same hundred thousand tickets for two thousand films.
#[divan::bench]
fn festival(bencher: divan::Bencher) {
    let log = log(100_000, 2_000);
    bencher.bench(|| topchart::top_films(divan::black_box(&log), 10));
}
