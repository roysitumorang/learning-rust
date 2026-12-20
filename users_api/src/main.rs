mod error;
mod users;

use std::time::Duration;

use axum::{Router, routing::get};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

// Shared state handed to every handler. Clone is cheap: PgPool is an Arc inside.
#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Structured logging, like slog / zap. Control with RUST_LOG=debug
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL")?;
    let db = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&database_url)
        .await?;

    // Run SQL files from ./migrations at startup (embedded at compile time)
    sqlx::migrate!().run(&db).await?;

    let state = AppState { db };
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(users::router())
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

// Finish in-flight requests on Ctrl+C, like http.Server.Shutdown in Go
async fn shutdown_signal() {
    tokio::signal::ctrl_c().await.expect("install Ctrl+C handler");
    tracing::info!("shutting down");
}
