use crate::Message;
use axum::{http::StatusCode, Json};
use std::error::Error;
use tokio_postgres::error::SqlState;

fn error_response(status: StatusCode, message: &str) -> (StatusCode, Json<Message>) {
    let msg = Message {
        message: message.to_string(),
        ..Default::default()
    };

    (status, Json(msg))
}

/// Maps non-database failures (e.g. connection pool errors) to a generic 500,
/// logging the underlying error server-side.
pub fn internal_error<E: Error>(err: E) -> (StatusCode, Json<Message>) {
    tracing::error!(error = %err, "internal error");
    error_response(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL SERVER ERROR")
}

/// Maps a `tokio_postgres::Error` to a client-safe response without leaking
/// database details. The full error is logged server-side.
pub fn db_error(err: tokio_postgres::Error) -> (StatusCode, Json<Message>) {
    tracing::error!(error = ?err, "database error");

    match err.code() {
        Some(code) if *code == SqlState::UNIQUE_VIOLATION => {
            error_response(StatusCode::CONFLICT, "Channel already exists")
        }
        Some(code) if *code == SqlState::FOREIGN_KEY_VIOLATION => {
            error_response(StatusCode::CONFLICT, "Referenced resource conflict")
        }
        Some(code)
            if *code == SqlState::CHECK_VIOLATION || *code == SqlState::NOT_NULL_VIOLATION =>
        {
            error_response(StatusCode::BAD_REQUEST, "Invalid request data")
        }
        _ => error_response(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL SERVER ERROR"),
    }
}
