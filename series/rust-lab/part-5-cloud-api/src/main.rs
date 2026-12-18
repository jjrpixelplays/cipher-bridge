//! notes-api: a small JSON API built with axum 0.8 and tokio.
mod validate;

use axum::extract::{DefaultBodyLimit, State};
use axum::{Json, Router, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
struct Note {
    title: String,
    body: String,
}

type Db = Arc<Mutex<Vec<Note>>>;
type ApiError = (StatusCode, String);

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let db: Db = Arc::default();
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/notes", get(list).post(create))
        .layer(DefaultBodyLimit::max(16 * 1024)) // reject huge bodies
        .with_state(db);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("notes-api listening on {addr}");
    axum::serve(listener, app).with_graceful_shutdown(shutdown()).await
}

async fn list(State(db): State<Db>) -> Json<Vec<Note>> {
    Json(db.lock().unwrap().clone())
}

async fn create(
    State(db): State<Db>,
    Json(note): Json<Note>,
) -> Result<StatusCode, ApiError> {
    let mut notes = db.lock().unwrap();
    validate::check(&note.title, &note.body, notes.len())
        .map_err(|msg| (StatusCode::UNPROCESSABLE_ENTITY, msg))?;
    notes.push(note);
    Ok(StatusCode::CREATED)
}

/// Finish in-flight requests when Docker or Kubernetes sends SIGTERM
/// (Linux/macOS), or on Ctrl+C anywhere, including Windows.
async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term =
            signal(SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = term.recv() => {},
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
    println!("shutting down");
}
