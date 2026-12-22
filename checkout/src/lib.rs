//! A box office: selling a ticket paid for by card (Chapter 40).
//!
//! The order: check the idempotency key, take the seat, charge the card.
//! If the payment fails, the seat is released.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Mutex;
use std::time::Instant;

use tracing::{debug, info, warn};

/// A request from the box office.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellRequest {
    /// The idempotency key: one per purchase.
    pub key: String,
    pub session_id: u32,
    pub seat: u32,
    /// The price in kopecks.
    pub price: i64,
    /// Where to send the ticket.
    pub customer_email: String,
    /// The card token from the payment provider.
    pub card_token: String,
}

/// A sold ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub session_id: u32,
    pub seat: u32,
    pub price: i64,
    /// The provider's charge number.
    pub charge_id: String,
}

/// A payment provider's error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentError {
    pub message: String,
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// A payment provider.
pub trait Payments: Send + Sync {
    /// Charges `amount` kopecks and returns the charge number.
    fn charge(&self, card_token: &str, amount: i64) -> Result<String, PaymentError>;
}

/// A provider for tests: declines cards whose token ends in `0000`.
#[derive(Debug, Default)]
pub struct FakePayments {
    charges: Mutex<u64>,
}

impl Payments for FakePayments {
    fn charge(&self, card_token: &str, amount: i64) -> Result<String, PaymentError> {
        if card_token.ends_with("0000") {
            // Real providers answer like this: the card token is in the error text.
            return Err(PaymentError {
                message: format!("card {card_token} declined: insufficient funds"),
            });
        }
        let mut n = self.charges.lock().unwrap_or_else(|p| p.into_inner());
        *n += 1;
        Ok(format!("ch_{n:06}_{amount}"))
    }
}

/// Why a ticket wasn't sold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SellError {
    /// The seat is taken by another purchase.
    SeatTaken,
    /// The key was already used for another purchase.
    KeyReused,
    /// The payment failed.
    Declined(PaymentError),
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::SeatTaken => write!(f, "seat taken"),
            SellError::KeyReused => write!(f, "key already used for another purchase"),
            SellError::Declined(e) => write!(f, "payment failed: {e}"),
        }
    }
}

impl std::error::Error for SellError {}

#[derive(Default)]
struct State {
    /// Key → request and ticket.
    done: HashMap<String, (SellRequest, Ticket)>,
    taken: HashSet<(u32, u32)>,
}

/// A box office with the payment provider `P`.
pub struct Checkout<P> {
    payments: P,
    state: Mutex<State>,
}

impl<P: Payments> Checkout<P> {
    pub fn new(payments: P) -> Self {
        Self { payments, state: Mutex::new(State::default()) }
    }

    /// Sells a ticket. A repeat with the same key and the same data returns the same ticket.
    ///
    /// Writes a `sell` span with the screening, seat, and key, and counts outcomes in the
    /// `checkout_sales_total` metric. The email and the card token are written nowhere:
    /// neither to the logs nor to metric labels.
    #[tracing::instrument(
        name = "sell",
        skip_all,
        fields(session = request.session_id, seat = request.seat, key = %request.key),
    )]
    pub fn sell(&self, request: &SellRequest) -> Result<Ticket, SellError> {
        let (outcome, result) = self.try_sell(request);
        metrics::counter!("checkout_sales_total", "outcome" => outcome.label()).increment(1);
        result
    }

    fn try_sell(&self, request: &SellRequest) -> (Outcome, Result<Ticket, SellError>) {
        {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            if let Some((earlier, ticket)) = state.done.get(&request.key) {
                if earlier == request {
                    debug!("repeated request, ticket already sold");
                    return (Outcome::Repeat, Ok(ticket.clone()));
                }
                info!("key already used for another purchase");
                return (Outcome::KeyReused, Err(SellError::KeyReused));
            }
            if !state.taken.insert((request.session_id, request.seat)) {
                info!("seat taken");
                return (Outcome::SeatTaken, Err(SellError::SeatTaken));
            }
        }
        // The payment runs without the lock: the provider takes a while to answer.
        let started = Instant::now();
        let charged = self.payments.charge(&request.card_token, request.price);
        let result = if charged.is_ok() { "ok" } else { "declined" };
        metrics::histogram!("checkout_payment_seconds", "result" => result)
            .record(started.elapsed().as_secs_f64());
        match charged {
            Ok(charge_id) => {
                info!(%charge_id, price = request.price, "sold");
                let ticket = Ticket {
                    session_id: request.session_id,
                    seat: request.seat,
                    price: request.price,
                    charge_id,
                };
                let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
                state.done.insert(request.key.clone(), (request.clone(), ticket.clone()));
                (Outcome::Sold, Ok(ticket))
            }
            Err(e) => {
                // We don't log the provider's error text: the card token is in it.
                warn!("payment declined, seat released");
                let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
                state.taken.remove(&(request.session_id, request.seat));
                (Outcome::Declined, Err(SellError::Declined(e)))
            }
        }
    }
}

/// The outcome of a sale, for the metric. Exactly five labels, however many purchases.
#[derive(Debug, Clone, Copy)]
enum Outcome {
    Sold,
    Repeat,
    SeatTaken,
    KeyReused,
    Declined,
}

impl Outcome {
    fn label(self) -> &'static str {
        match self {
            Outcome::Sold => "sold",
            Outcome::Repeat => "repeat",
            Outcome::SeatTaken => "seat_taken",
            Outcome::KeyReused => "key_reused",
            Outcome::Declined => "declined",
        }
    }
}
