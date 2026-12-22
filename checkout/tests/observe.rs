//! What the box office writes to logs and metrics. The tracing subscriber writes to
//! a buffer, `DebuggingRecorder` collects the metrics: we don't touch global state.

use std::io::Write;
use std::sync::{Arc, Mutex};

use checkout::{Checkout, FakePayments, SellRequest};
use metrics_util::debugging::{DebugValue, DebuggingRecorder};
use tracing_subscriber::fmt::format::FmtSpan;

#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("buffer not poisoned").extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A metric: name, labels, and value.
type Metric = (String, Vec<(String, String)>, DebugValue);

/// Runs `run` with a subscriber and a metrics recorder, returns the logs and the metrics.
fn observe(run: impl FnOnce()) -> (String, Vec<Metric>) {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .without_time()
        .with_span_events(FmtSpan::FULL)
        .with_writer(move || writer.clone())
        .finish();
    let recorder = DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    tracing::subscriber::with_default(subscriber, || metrics::with_local_recorder(&recorder, run));
    let logs = String::from_utf8_lossy(&buffer.0.lock().expect("buffer not poisoned")).into_owned();
    let metrics = snapshotter
        .snapshot()
        .into_vec()
        .into_iter()
        .map(|(key, _, _, value)| {
            let key = key.key();
            let labels =
                key.labels().map(|l| (l.key().to_string(), l.value().to_string())).collect();
            (key.name().to_string(), labels, value)
        })
        .collect();
    (logs, metrics)
}

fn request(i: u32, seat: u32, declined: bool) -> SellRequest {
    SellRequest {
        key: format!("key-{i}"),
        session_id: 1,
        seat,
        price: 45_000,
        customer_email: format!("user-{i}@mail.test"),
        card_token: format!("tok_live_{i}{}", if declined { "0000" } else { "4242" }),
    }
}

/// 100 purchases: every fifth is for a seat already taken, ten are declined by the bank.
fn hundred_purchases() {
    let checkout = Checkout::new(FakePayments::default());
    for i in 0..100 {
        let seat = if i % 5 == 4 { 1 } else { i + 1 };
        let _ = checkout.sell(&request(i, seat, i % 10 == 7));
    }
}

#[test]
fn no_email_or_card_token_in_logs() {
    let (logs, _) = observe(hundred_purchases);
    assert!(!logs.is_empty());
    assert!(!logs.contains("@mail.test"), "email in the logs");
    assert!(!logs.contains("tok_live_"), "card token in the logs");
}

#[test]
fn expected_refusals_are_not_errors() {
    let (logs, _) = observe(hundred_purchases);
    let errors: Vec<&str> = logs.lines().filter(|l| l.starts_with("ERROR")).collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(logs.lines().filter(|l| l.trim_start().starts_with("WARN")).count(), 10);
}

#[test]
fn metric_labels_have_few_values() {
    let (_, metrics) = observe(hundred_purchases);
    let sales: Vec<&Metric> =
        metrics.iter().filter(|(name, _, _)| name == "checkout_sales_total").collect();
    // Five outcomes, not a hundred purchases.
    assert!(sales.len() <= 5, "{sales:?}");
    for (_, labels, _) in &metrics {
        for (_, value) in labels {
            assert!(
                !value.contains('@') && !value.starts_with("tok_") && !value.starts_with("key-"),
                "{value}"
            );
        }
    }
    let sold = sales
        .iter()
        .find(|(_, labels, _)| labels == &[("outcome".to_string(), "sold".to_string())]);
    assert!(matches!(sold, Some((_, _, DebugValue::Counter(70)))), "{sold:?}");
}
