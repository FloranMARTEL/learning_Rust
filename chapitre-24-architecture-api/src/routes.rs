use crate::{
    error::AppError,
    model::{CreateTodo, ListResponse, Todo},
    repo::TodoRepo,
    service,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};

/// Construit le `Router` avec `TodoRepo` comme état partagé :
/// - `GET /health` -> 200 `"ok"`
/// - `POST /todos` -> 201 `Json<Todo>` (titre vide -> 400)
/// - `GET /todos` -> 200 `Json<ListResponse<Todo>>`
/// - `GET /todos/{id}` -> 200 `Json<Todo>` ou 404
/// - `DELETE /todos/{id}` -> 204 ou 404
pub fn router(repo: TodoRepo) -> Router {
    todo!()
}

async fn health() -> &'static str {
    todo!()
}

async fn create(
    State(repo): State<TodoRepo>,
    Json(input): Json<CreateTodo>,
) -> Result<(StatusCode, Json<Todo>), AppError> {
    todo!()
}

async fn list(State(repo): State<TodoRepo>) -> Result<Json<ListResponse<Todo>>, AppError> {
    todo!()
}

async fn get_by_id(
    State(repo): State<TodoRepo>,
    Path(id): Path<String>,
) -> Result<Json<Todo>, AppError> {
    todo!()
}

async fn remove(
    State(repo): State<TodoRepo>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    todo!()
}
