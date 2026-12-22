//! Ticket prices: a theater's base price and a Tuesday discount behind a flag.
//!
//! The flag lives in the same configuration as the prices. The service rereads it on the
//! fly, so the discount goes on theater by theater and off as a whole without a release.

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    str::FromStr,
};
use tokio::sync::watch;

/// The day of the week of a screening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// An unknown name for a day of the week.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDay(pub String);

impl FromStr for Weekday {
    type Err = UnknownDay;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "mon" => Ok(Weekday::Mon),
            "tue" => Ok(Weekday::Tue),
            "wed" => Ok(Weekday::Wed),
            "thu" => Ok(Weekday::Thu),
            "fri" => Ok(Weekday::Fri),
            "sat" => Ok(Weekday::Sat),
            "sun" => Ok(Weekday::Sun),
            other => Err(UnknownDay(other.to_string())),
        }
    }
}

/// A gradual rollout: a master switch and a list of theaters where the feature is live.
///
/// The switch is separate from the list so that in an emergency you can turn everything off
/// with one field, then turn it back on without recalling which theaters you had reached.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rollout {
    /// The master switch. `false` means the feature is off everywhere.
    pub enabled: bool,
    /// The theaters where the feature is on.
    pub cinemas: BTreeSet<String>,
}

impl Rollout {
    /// Whether the feature is on for this theater.
    pub fn is_on(&self, cinema: &str) -> bool {
        self.enabled && self.cinemas.contains(cinema)
    }
}

/// The price configuration.
///
/// Unknown fields are silently skipped (no `deny_unknown_fields`): the previous version of
/// the service reads the new one's configuration, so a settings file can't block rollback.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Config {
    /// Theater → base price in rubles.
    pub cinemas: HashMap<String, u32>,
    /// A 30% discount on Tuesdays. If it isn't in the file, it's off.
    #[serde(default)]
    pub tuesday_discount: Rollout,
}

impl Config {
    /// Parses the configuration from JSON.
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// The price of a ticket at a theater on this day. `None` means the theater is unknown.
    pub fn price(&self, cinema: &str, day: Weekday) -> Option<u32> {
        let base = *self.cinemas.get(cinema)?;
        if day == Weekday::Tue && self.tuesday_discount.is_on(cinema) {
            Some(seventy_percent(base))
        } else {
            Some(base)
        }
    }
}

/// 70% of the price, rounded to the ruble, half up: 455 → 318.5 → 319.
fn seventy_percent(price: u32) -> u32 {
    // 70% of a u32 is always less than u32::MAX, so there can't be an error here.
    u32::try_from((u64::from(price) * 7 + 5) / 10).unwrap_or(price)
}

#[derive(Deserialize)]
struct PriceQuery {
    cinema: String,
    day: String,
}

/// The answer to a price request.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PriceAnswer {
    /// The theater.
    pub cinema: String,
    /// The day of the week.
    pub day: Weekday,
    /// The price in rubles.
    pub price: u32,
}

/// Routes: `/health`, `/price?cinema=…&day=…`, and `/flags`: which flags are on right now.
///
/// Each request reads the latest configuration from a `watch` channel; the channel's sender
/// is whatever rereads the file (see `main.rs`) or a test.
pub fn app(config: watch::Receiver<Config>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/price", get(price))
        .route("/flags", get(flags))
        .with_state(config)
}

async fn price(
    State(config): State<watch::Receiver<Config>>,
    Query(q): Query<PriceQuery>,
) -> Result<Json<PriceAnswer>, (StatusCode, String)> {
    let day: Weekday = q
        .day
        .parse()
        .map_err(|UnknownDay(d)| (StatusCode::BAD_REQUEST, format!("unknown day \"{d}\"")))?;
    let price = config
        .borrow()
        .price(&q.cinema, day)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("unknown theater \"{}\"", q.cinema)))?;
    Ok(Json(PriceAnswer { cinema: q.cinema, day, price }))
}

/// The answer to `/flags`: the state of the flags as this instance of the service sees it.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Flags {
    /// The Tuesday discount.
    pub tuesday_discount: Rollout,
}

async fn flags(State(config): State<watch::Receiver<Config>>) -> Json<Flags> {
    Json(Flags { tuesday_discount: config.borrow().tuesday_discount.clone() })
}
