//! A summary of free seats: we ask every theater in the chain at once and wait for
//! each no longer than the deadline. Whoever is late goes in as "no answer".

use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::timeout;

/// One theater's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Free(u32),
    NoAnswer,
}

/// How to ask a theater.
#[derive(Debug, Clone)]
pub enum Source {
    /// A modern asynchronous client: answers after `delay`.
    Online { delay: Duration, free: u32 },
    /// An old synchronous library: blocks the thread for `delay`.
    Legacy { delay: Duration, free: u32 },
}

/// A theater in the chain.
#[derive(Debug, Clone)]
pub struct Cinema {
    pub name: &'static str,
    pub source: Source,
}

/// A synchronous call, as in the old library: the thread is stuck while we wait.
pub fn legacy_free_seats(delay: Duration, free: u32) -> u32 {
    std::thread::sleep(delay);
    free
}

async fn ask(source: Source) -> u32 {
    match source {
        Source::Online { delay, free } => {
            tokio::time::sleep(delay).await;
            free
        }
        // The blocking call goes to a separate thread pool, and the runtime's worker
        // threads go on serving the other theaters.
        Source::Legacy { delay, free } => {
            tokio::task::spawn_blocking(move || legacy_free_seats(delay, free))
                .await
                .expect("the survey thread panicked")
        }
    }
}

/// Asks all the theaters at once and waits for each no longer than `limit`.
/// The answers come in the order of the theaters.
pub async fn survey(cinemas: &[Cinema], limit: Duration) -> Vec<(&'static str, Answer)> {
    let mut tasks = JoinSet::new();
    for (i, cinema) in cinemas.iter().enumerate() {
        let source = cinema.source.clone();
        tasks.spawn(async move {
            let answer = match timeout(limit, ask(source)).await {
                Ok(free) => Answer::Free(free),
                Err(_) => Answer::NoAnswer,
            };
            (i, answer)
        });
    }
    let mut answers = vec![Answer::NoAnswer; cinemas.len()];
    while let Some(done) = tasks.join_next().await {
        let (i, answer) = done.expect("a survey task panicked");
        answers[i] = answer;
    }
    cinemas.iter().map(|c| c.name).zip(answers).collect()
}
