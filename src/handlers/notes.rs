use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    AppState,
    errors::{AppError, AppResult},
    models::note::{CreateNote, Note, UpdatedNote},
};

// create
pub async fn create_note(
    State(state): State<AppState>,
    Json(payload): Json<CreateNote>,
) -> AppResult<(StatusCode, Json<Note>)> {
    let id = Uuid::new_v4();

    // let note =
    sqlx::query_as!(
        Note,
        r#"
        INSERT INTO notes (id, title, content)
        VALUES (?, ?, ?)
        "#,
        id,
        payload.title,
        payload.content
    )
    .execute(&state.db)
    .await?;

    let note = Note {
        id: id.to_string(),
        title: payload.title,
        content: payload.content,
        created_at: Some(Utc::now()),
        updated_at: Some(Utc::now()),
    };

    Ok((StatusCode::CREATED, Json(note)))
}

// get all
pub async fn list_notes(State(state): State<AppState>) -> AppResult<Json<Vec<Note>>> {
    let notes = sqlx::query_as!(Note, "SELECT * FROM notes ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(notes))
}

// get one
pub async fn get_note(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Note>> {
    let note = sqlx::query_as!(Note, "SELECT * FROM notes WHERE id = ?", id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(note))
}

// update
pub async fn update_note(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatedNote>,
) -> AppResult<Json<Note>> {
    let mut note = sqlx::query_as!(Note, "SELECT * FROM notes WHERE id = ? ", id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    // only update when payload as data
    if let Some(title) = payload.title {
        note.title = title;
    }

    if let Some(content) = payload.content {
        note.content = content;
    }

    sqlx::query!(
        "UPDATE notes SET title = ?, content = ?  WHERE id = ?",
        note.title,
        note.content,
        id
    )
    .execute(&state.db)
    .await?;

    // return updated
    let updated = sqlx::query_as!(Note, "SELECT * FROM notes WHERE id = ?", id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(updated))
}

// delete
pub async fn delete_note(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let result = sqlx::query!("DELETE FROM notes WHERE id = ? ", id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}
