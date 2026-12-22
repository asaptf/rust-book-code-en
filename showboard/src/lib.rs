//! A board of screenings: the film program from a JSON file, served over HTTP.

use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// A screening on the board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Showing {
    /// The film.
    pub title: String,
    /// The hall.
    pub hall: u32,
    /// The start, "HH:MM".
    pub start: String,
}

/// Parses the film program from JSON.
pub fn parse(json: &str) -> Result<Vec<Showing>, serde_json::Error> {
    serde_json::from_str(json)
}

/// The routes: `/health` and `/showings`.
pub fn app(showings: Vec<Showing>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/showings", get(list))
        .with_state(Arc::new(showings))
}

async fn list(State(showings): State<Arc<Vec<Showing>>>) -> Json<Vec<Showing>> {
    Json(showings.as_ref().clone())
}
