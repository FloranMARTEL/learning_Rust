use crate::{
    auth::{self, AuthUser},
    error::AppError,
    model::{AuthResponse, CreateTask, Login, Register, Task, TaskPage, TaskQuery, UpdateTask},
    store::Store,
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
    Json, Router,
};
use serde_json::{json, Value};

/// Routeur complet de l'API capstone :
/// - `GET /health` -> 200 `{"status":"ok"}`
/// - `POST /auth/register` -> 201 `AuthResponse` (400 / 409)
/// - `POST /auth/login` -> 200 `AuthResponse` (400 / 401)
/// - `GET /tasks` -> 200 `TaskPage` (401 sans JWT)
/// - `POST /tasks` -> 201 `Task` (400 / 401)
/// - `GET /tasks/{id}` -> 200 `Task` ou 404 (401 sans JWT)
/// - `PATCH /tasks/{id}` -> 200 `Task` ou 404 (401 sans JWT)
/// - `DELETE /tasks/{id}` -> 204 ou 404 (401 sans JWT)
pub fn router(store: Store) -> Router {
    todo!()
}

async fn health() -> Json<Value> {
    todo!()
}

async fn register(
    State(store): State<Store>,
    Json(input): Json<Register>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    todo!()
}

async fn login(
    State(store): State<Store>,
    Json(input): Json<Login>,
) -> Result<Json<AuthResponse>, AppError> {
    todo!()
}

async fn list(
    State(store): State<Store>,
    AuthUser(user_id): AuthUser,
    Query(query): Query<TaskQuery>,
) -> Result<Json<TaskPage>, AppError> {
    todo!()
}

async fn create(
    State(store): State<Store>,
    AuthUser(user_id): AuthUser,
    Json(input): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    todo!()
}

async fn get_one(
    State(store): State<Store>,
    AuthUser(user_id): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Task>, AppError> {
    todo!()
}

async fn update(
    State(store): State<Store>,
    AuthUser(user_id): AuthUser,
    Path(id): Path<String>,
    Json(input): Json<UpdateTask>,
) -> Result<Json<Task>, AppError> {
    todo!()
}

async fn remove(
    State(store): State<Store>,
    AuthUser(user_id): AuthUser,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    todo!()
}
