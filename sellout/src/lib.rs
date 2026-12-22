//! Several box offices sell tickets for one hall, each in its own thread.
//!
//! A customer names seats in order of preference and gets the first free one.
//! The main rule: one seat, one ticket, however many box offices are working.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;

/// A customer in a box office queue.
#[derive(Debug, Clone)]
pub struct Request {
    pub customer: u32,
    /// Seat numbers, starting with the one they want most.
    pub wanted: Vec<usize>,
}

/// A sold ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub seat: usize,
    pub customer: u32,
}

/// A hall: who each seat has been sold to.
#[derive(Debug)]
pub struct Hall {
    owners: Vec<Option<u32>>,
}

impl Hall {
    pub fn new(seats: usize) -> Self {
        Hall { owners: vec![None; seats] }
    }

    /// Sells the first free seat of the wanted ones. The check and the sale are one call:
    /// nobody can get in between them while `&mut self` is held.
    pub fn sell(&mut self, request: &Request) -> Option<Ticket> {
        let seat = request.wanted.iter().copied().find(|&s| self.owners.get(s) == Some(&None))?;
        self.owners[seat] = Some(request.customer);
        Some(Ticket { seat, customer: request.customer })
    }

    pub fn sold(&self) -> usize {
        self.owners.iter().filter(|o| o.is_some()).count()
    }
}

/// The result of a day's sales.
#[derive(Debug)]
pub struct Day {
    pub tickets: Vec<Ticket>,
    pub sold: usize,
    pub revenue: u64,
}

/// Each queue is a separate box office with its own thread. A ticket costs `price`.
pub fn run_box_offices(seats: usize, price: u64, queues: &[Vec<Request>]) -> Day {
    let hall = Mutex::new(Hall::new(seats));
    let revenue = AtomicU64::new(0);
    let (tx, rx) = mpsc::channel();
    thread::scope(|s| {
        for queue in queues {
            let tx = tx.clone();
            let (hall, revenue) = (&hall, &revenue);
            s.spawn(move || {
                for request in queue {
                    // We hold the lock for exactly one sale.
                    let ticket = hall.lock().unwrap().sell(request);
                    if let Some(ticket) = ticket {
                        revenue.fetch_add(price, Ordering::Relaxed);
                        tx.send(ticket).unwrap();
                    }
                }
            });
        }
    });
    // All the senders except the original one are gone along with the threads; without
    // this `drop`, the loop below would wait forever.
    drop(tx);
    let tickets: Vec<Ticket> = rx.iter().collect();
    let sold = hall.into_inner().unwrap().sold();
    Day { tickets, sold, revenue: revenue.into_inner() }
}
