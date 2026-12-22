//! A board of screenings. SHOWBOARD_ADDR is the address, SHOWBOARD_FILMS the film list.

use std::env;

#[tokio::main]
async fn main() {
    let addr = env::var("SHOWBOARD_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let path = env::var("SHOWBOARD_FILMS").unwrap_or_else(|_| "data/films.json".to_string());

    let json = match tokio::fs::read_to_string(&path).await {
        Ok(json) => json,
        Err(e) => {
            eprintln!("can't read the film program {path}: {e}");
            std::process::exit(1);
        }
    };
    let showings = match showboard::parse(&json) {
        Ok(showings) => showings,
        Err(e) => {
            eprintln!("the film program {path} is corrupted: {e}");
            std::process::exit(1);
        }
    };

    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("can't open {addr}: {e}");
            std::process::exit(1);
        }
    };
    println!("board listening on {addr}, screenings: {}", showings.len());
    let server = axum::serve(listener, showboard::app(showings)).with_graceful_shutdown(stop());
    if let Err(e) = server.await {
        eprintln!("server stopped: {e}");
        std::process::exit(1);
    }
}

/// Waits for Ctrl+C or SIGTERM. `docker stop` sends SIGTERM: without a handler, a process
/// with PID 1 doesn't notice it, and 10 seconds later the container is killed.
async fn stop() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            eprintln!("can't subscribe to Ctrl+C: {e}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut term) => {
                term.recv().await;
            }
            Err(e) => {
                eprintln!("can't subscribe to SIGTERM: {e}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
    println!("board is stopping");
}
