use std::borrow::Cow;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{DateTime, Utc};
use futures_util::TryStreamExt;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::AppState;
use crate::error::{AppError, AppResult};

// DB row + JSON response. FromRow maps columns to fields (like sqlx/scany in Go).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

// A borrowed view of a row for read-only endpoints. The &str fields point into
// the row's own buffer, so listing 100 users skips 200 String allocations.
// The lifetime 'r says "this can't outlive the PgRow it borrows from".
#[derive(Serialize, sqlx::FromRow)]
struct UserRef<'r> {
    id: i64,
    name: &'r str,
    email: &'r str,
    created_at: DateTime<Utc>,
}

// Request bodies. Deserialize replaces `json:"name"` struct tags.
#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUser {
    pub name: Option<String>, // missing JSON field -> None
    pub email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    20
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(list_users).post(create_user))
        .route(
            "/users/{id}",
            get(get_user).patch(update_user).delete(delete_user),
        )
}

// GET /users?limit=10&offset=0
async fn list_users(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> AppResult<Response> {
    let limit = params.limit.clamp(1, 100);
    // fetch() streams rows; collecting into a Vec sized to `limit` avoids the
    // grow-and-copy steps fetch_all() would do.
    let mut rows = Vec::with_capacity(limit as usize);
    let mut stream =
        sqlx::query("SELECT id, name, email, created_at FROM users ORDER BY id LIMIT $1 OFFSET $2")
            .bind(limit)
            .bind(params.offset.max(0))
            .fetch(&state.db);
    while let Some(row) = stream.try_next().await? {
        rows.push(row);
    }
    drop(stream); // release the connection before we serialize
    // Decode each row as a borrowed UserRef; `rows` stays alive until we're done.
    let users = rows
        .iter()
        .map(UserRef::from_row)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json_list(&users))
}

// Like Json(users), but sizes the output buffer up front. Axum's Json starts
// at 128 bytes and doubles as it goes, which reallocates and copies ~10 times
// for a 100-user page. (Same idea as make([]byte, 0, n) + json.NewEncoder.)
fn json_list<T: Serialize>(items: &[T]) -> Response {
    const BYTES_PER_ITEM: usize = 128; // a User is ~100 bytes of JSON
    let mut buf = Vec::with_capacity(2 + items.len() * BYTES_PER_ITEM);
    match serde_json::to_writer(&mut buf, items) {
        Ok(()) => ([(header::CONTENT_TYPE, "application/json")], buf).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "serialize response");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

// GET /users/42
async fn get_user(State(state): State<AppState>, Path(id): Path<i64>) -> AppResult<Json<User>> {
    let user = find_user(&state.db, id).await?.ok_or(AppError::NotFound)?;
    Ok(Json(user))
}

// POST /users  {"name": "...", "email": "..."}
async fn create_user(
    State(state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> AppResult<(StatusCode, Json<User>)> {
    let name = input.name.trim();
    let email = normalize_email(&input.email);
    validate_name(name)?;
    validate_email(&email)?;

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email) VALUES ($1, $2)
         RETURNING id, name, email, created_at",
    )
    .bind(name)
    .bind(email.as_ref())
    .fetch_one(&state.db)
    .await
    .map_err(map_unique_violation)?;

    Ok((StatusCode::CREATED, Json(user)))
}

// PATCH /users/42  {"name": "new name"}
// One round trip: COALESCE keeps the current value for fields that are None,
// instead of SELECT-then-UPDATE (two round trips and a copy of the row).
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateUser>,
) -> AppResult<Json<User>> {
    let name = input.name.as_deref().map(str::trim);
    let email = input.email.as_deref().map(normalize_email);
    if let Some(name) = name {
        validate_name(name)?;
    }
    if let Some(email) = &email {
        validate_email(email)?;
    }

    let user = sqlx::query_as::<_, User>(
        "UPDATE users SET name = COALESCE($1, name), email = COALESCE($2, email)
         WHERE id = $3
         RETURNING id, name, email, created_at",
    )
    .bind(name)
    .bind(email.as_deref())
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(map_unique_violation)?
    .ok_or(AppError::NotFound)?;

    Ok(Json(user))
}

// DELETE /users/42
async fn delete_user(State(state): State<AppState>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn find_user(db: &PgPool, id: i64) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT id, name, email, created_at FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(db) // Option<User> instead of sql.ErrNoRows
        .await
}

fn validate_name(name: &str) -> AppResult<()> {
    if name.is_empty() {
        return Err(AppError::BadRequest("name is required"));
    }
    Ok(())
}

fn validate_email(email: &str) -> AppResult<()> {
    if !email.contains('@') {
        return Err(AppError::BadRequest("email is invalid"));
    }
    Ok(())
}

// Trim and lowercase, but only allocate when something actually changes.
// Most clients already send lowercase emails, so this usually borrows.
fn normalize_email(email: &str) -> Cow<'_, str> {
    let email = email.trim();
    if email.bytes().any(|b| b.is_ascii_uppercase()) || !email.is_ascii() {
        Cow::Owned(email.to_lowercase())
    } else {
        Cow::Borrowed(email)
    }
}

// Postgres error 23505 = unique_violation
fn map_unique_violation(e: sqlx::Error) -> AppError {
    match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => AppError::Conflict,
        _ => AppError::Database(e),
    }
}
