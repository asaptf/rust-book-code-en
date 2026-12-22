//! Ticket sales stored in SQLite (Chapter 39).
//!
//! A box office may repeat a request: the connection dropped, there was no answer,
//! and it sends the same thing again with the same idempotency key. That must not
//! sell a second ticket.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};

/// A ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub id: i64,
    pub session_id: i64,
    pub seat: i64,
    pub price: i64,
}

/// A box office's request to sell a ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellRequest {
    /// The idempotency key: the box office makes one up once per purchase.
    pub key: String,
    pub session_id: i64,
    pub seat: i64,
    /// The price in kopecks.
    pub price: i64,
}

/// Why a ticket wasn't sold.
#[derive(Debug)]
pub enum SellError {
    /// No such screening.
    NoSession,
    /// No such seat in the hall: seats are numbered from 1 to `sessions.seats`.
    NoSeat,
    /// The seat has already been sold under another key.
    SeatTaken,
    /// The key was already used for another purchase (another screening, seat, or price).
    KeyReused,
    /// A database error.
    Db(sqlx::Error),
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::NoSession => write!(f, "no such screening"),
            SellError::NoSeat => write!(f, "no such seat"),
            SellError::SeatTaken => write!(f, "seat already sold"),
            SellError::KeyReused => write!(f, "key already used for another purchase"),
            SellError::Db(e) => write!(f, "database error: {e}"),
        }
    }
}

impl std::error::Error for SellError {}

impl From<sqlx::Error> for SellError {
    fn from(e: sqlx::Error) -> Self {
        SellError::Db(e)
    }
}

/// Opens the database (creating the file if there isn't one) and applies the migrations.
pub async fn connect(url: &str, max_connections: u32) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool =
        SqlitePoolOptions::new().max_connections(max_connections).connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

/// Adds a screening and returns its number.
pub async fn add_session(
    pool: &SqlitePool,
    film: &str,
    hall: i64,
    seats: i64,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("INSERT INTO sessions (film, hall, seats) VALUES (?, ?, ?) RETURNING id")
            .bind(film)
            .bind(hall)
            .bind(seats)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

/// A screening's sold tickets, by seat number.
///
/// The query is checked at compile time: `query_as!` compares columns and types
/// with the database or with the query cache in `.sqlx/`.
pub async fn tickets_for(pool: &SqlitePool, session_id: i64) -> Result<Vec<Ticket>, sqlx::Error> {
    sqlx::query_as!(
        Ticket,
        "SELECT id, session_id, seat, price FROM tickets WHERE session_id = ? ORDER BY seat",
        session_id
    )
    .fetch_all(pool)
    .await
}

/// Sells a ticket.
///
/// - The first request with a new key sells the seat and returns the ticket.
/// - A repeat with the same key and the same screening, seat, and price returns
///   the same ticket and sells nothing.
/// - The same key with different data is [`SellError::KeyReused`].
/// - A seat taken under another key is [`SellError::SeatTaken`].
/// - No such screening or seat is [`SellError::NoSession`] or [`SellError::NoSeat`].
///
/// The function is called concurrently from many tasks sharing a connection pool.
pub async fn sell(pool: &SqlitePool, request: &SellRequest) -> Result<Ticket, SellError> {
    // One statement: the screening and seat check, the insert, and both uniqueness
    // checks run atomically, with no explicit transaction. On a conflict over either
    // UNIQUE constraint, no row is inserted and RETURNING returns nothing.
    let inserted: Option<(i64,)> = sqlx::query_as(
        "INSERT INTO tickets (session_id, seat, price, idempotency_key)
         SELECT id, ?2, ?3, ?4 FROM sessions WHERE id = ?1 AND ?2 BETWEEN 1 AND seats
         ON CONFLICT DO NOTHING
         RETURNING id",
    )
    .bind(request.session_id)
    .bind(request.seat)
    .bind(request.price)
    .bind(&request.key)
    .fetch_optional(pool)
    .await?;
    if let Some((id,)) = inserted {
        return Ok(Ticket {
            id,
            session_id: request.session_id,
            seat: request.seat,
            price: request.price,
        });
    }
    // Nothing was inserted. We find out why from data that's already committed:
    // the rows that caused the conflict are visible by now.
    let existing: Option<(i64, i64, i64, i64)> =
        sqlx::query_as("SELECT id, session_id, seat, price FROM tickets WHERE idempotency_key = ?")
            .bind(&request.key)
            .fetch_optional(pool)
            .await?;
    if let Some((id, session_id, seat, price)) = existing {
        return if (session_id, seat, price) == (request.session_id, request.seat, request.price) {
            Ok(Ticket { id, session_id, seat, price })
        } else {
            Err(SellError::KeyReused)
        };
    }
    let seats: Option<(i64,)> = sqlx::query_as("SELECT seats FROM sessions WHERE id = ?")
        .bind(request.session_id)
        .fetch_optional(pool)
        .await?;
    match seats {
        None => Err(SellError::NoSession),
        Some((seats,)) if !(1..=seats).contains(&request.seat) => Err(SellError::NoSeat),
        Some(_) => Err(SellError::SeatTaken),
    }
}
