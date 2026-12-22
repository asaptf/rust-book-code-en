//! `repertoire` is an HTTP service on top of the schedule library.

use std::process::ExitCode;

use repertoire::api::{Shared, app};

#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("repertoire: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<(), String> {
    let port = match std::env::var("PORT") {
        Ok(s) => s
            .parse::<u16>()
            .map_err(|_| format!("PORT must be a number from 0 to 65535, not `{s}`"))?,
        Err(_) => 3000,
    };
    // The local interface only: a service without authorization mustn't be reachable from
    // the network. In a container it's 0.0.0.0: a decision, not a default (Chapter 46).
    let address = ("127.0.0.1", port);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|e| format!("could not bind 127.0.0.1:{port}: {e}"))?;
    let local = listener.local_addr().map_err(|e| e.to_string())?;
    eprintln!("repertoire: listening on http://{local}");
    axum::serve(listener, app(Shared::default()))
        .await
        .map_err(|e| format!("the server stopped: {e}"))
}
