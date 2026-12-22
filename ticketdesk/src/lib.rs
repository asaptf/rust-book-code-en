//! A movie theater's box office after review: sales, refunds, seat changes, text
//! messages to customers, and an operations log. The desk is used from several
//! threads and from asynchronous handlers.
//!
//! Everything that has to change together (seats, money, the log) sits under one
//! lock. There is no lock order, because there is only one lock. While it is held
//! there is no `.await` and no second attempt to take it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const PRICE: u64 = 350;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub seat: usize,
    pub customer: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeskError {
    Taken,
    NotSold,
}

/// Sends a text message to a customer.
pub trait Sms {
    fn send(&self, customer: u32, text: String) -> impl Future<Output = ()> + Send;
}

/// All of the desk's state. It changes only under the `Desk::state` lock.
#[derive(Debug)]
struct State {
    owners: Vec<Option<u32>>,
    cash: u64,
    log: Vec<String>,
}

impl State {
    fn is_free(&self, seat: usize) -> bool {
        self.owners.get(seat) == Some(&None)
    }

    fn sell(&mut self, seat: usize, customer: u32) -> Result<Ticket, DeskError> {
        if !self.is_free(seat) {
            return Err(DeskError::Taken);
        }
        self.owners[seat] = Some(customer);
        self.cash += PRICE;
        self.log.push(format!("sold seat {seat} to customer {customer}"));
        Ok(Ticket { seat, customer })
    }
}

#[derive(Debug)]
pub struct Desk {
    state: Mutex<State>,
    operations: AtomicU64,
}

impl Desk {
    pub fn new(seats: usize) -> Self {
        Desk {
            state: Mutex::new(State { owners: vec![None; seats], cash: 0, log: Vec::new() }),
            operations: AtomicU64::new(0),
        }
    }

    /// A panic under the lock leaves the state consistent: every operation checks
    /// first and changes afterward. So poisoning is no reason to stop reading.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn count(&self) {
        // Just a counter for the screen, tied to nothing else: Relaxed is enough.
        self.operations.fetch_add(1, Ordering::Relaxed);
    }

    pub fn operations(&self) -> u64 {
        self.operations.load(Ordering::Relaxed)
    }

    pub fn cash(&self) -> u64 {
        self.state().cash
    }

    /// A copy of the log: the lock is not visible from outside.
    pub fn log(&self) -> Vec<String> {
        self.state().log.clone()
    }

    pub fn sell(&self, seat: usize, customer: u32) -> Result<Ticket, DeskError> {
        let ticket = self.state().sell(seat, customer)?;
        self.count();
        Ok(ticket)
    }

    pub fn refund(&self, seat: usize) -> Result<u32, DeskError> {
        let mut state = self.state();
        let customer =
            state.owners.get_mut(seat).and_then(Option::take).ok_or(DeskError::NotSold)?;
        state.cash -= PRICE;
        state.log.push(format!("refunded seat {seat}"));
        drop(state);
        self.count();
        Ok(customer)
    }

    /// Sells the first free seat of those wanted: search and sale under one lock.
    pub fn sell_best(&self, wanted: &[usize], customer: u32) -> Option<Ticket> {
        let mut state = self.state();
        let seat = wanted.iter().copied().find(|&s| state.is_free(s))?;
        let ticket = state.sell(seat, customer).ok();
        drop(state);
        self.count();
        ticket
    }

    /// Moves a customer to another seat: check, release, and booking under one lock.
    pub fn move_seat(&self, from: usize, to: usize) -> Result<(), DeskError> {
        let mut state = self.state();
        if !state.is_free(to) {
            return Err(DeskError::Taken);
        }
        let customer =
            state.owners.get_mut(from).and_then(Option::take).ok_or(DeskError::NotSold)?;
        state.owners[to] = Some(customer);
        state.log.push(format!("moved {from} -> {to}"));
        drop(state);
        self.count();
        Ok(())
    }

    /// Sells a seat and texts the customer about it. The lock is released before the
    /// `.await`: a slow SMS gateway does not hold up the desk.
    pub async fn sell_and_notify(
        &self,
        seat: usize,
        customer: u32,
        sms: &impl Sms,
    ) -> Result<Ticket, DeskError> {
        let ticket = self.sell(seat, customer)?;
        sms.send(customer, format!("Your seat: {seat}")).await;
        Ok(ticket)
    }
}
