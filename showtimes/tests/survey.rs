use std::time::Duration;

use showtimes::{Answer, Cinema, Source, survey};

fn online(name: &'static str, ms: u64, free: u32) -> Cinema {
    Cinema { name, source: Source::Online { delay: Duration::from_millis(ms), free } }
}

fn legacy(name: &'static str, ms: u64, free: u32) -> Cinema {
    Cinema { name, source: Source::Legacy { delay: Duration::from_millis(ms), free } }
}

/// Time is paused: tokio winds the clock itself, the test is instant and never flaky.
#[tokio::test(start_paused = true)]
async fn slow_cinema_becomes_no_answer_and_others_wait_in_parallel() {
    let start = tokio::time::Instant::now();
    let cinemas = [online("Zarya", 100, 12), online("Luch", 250, 3), online("Sever", 900, 40)];
    let answers = survey(&cinemas, Duration::from_millis(300)).await;
    assert_eq!(
        answers,
        [("Zarya", Answer::Free(12)), ("Luch", Answer::Free(3)), ("Sever", Answer::NoAnswer)]
    );
    // We waited for the longest one within the deadline, not for the sum.
    assert_eq!(start.elapsed(), Duration::from_millis(300));
}

/// Real time: the old synchronous client must not hold up the whole summary.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_cinema_does_not_hold_the_survey_past_the_limit() {
    let start = std::time::Instant::now();
    let cinemas = [legacy("Oktyabr", 2000, 7), online("Zarya", 50, 12), legacy("Mir", 30, 5)];
    let answers = survey(&cinemas, Duration::from_millis(300)).await;
    assert_eq!(
        answers,
        [("Oktyabr", Answer::NoAnswer), ("Zarya", Answer::Free(12)), ("Mir", Answer::Free(5))]
    );
    assert!(start.elapsed() < Duration::from_millis(1000), "waited {:?}", start.elapsed());
}
