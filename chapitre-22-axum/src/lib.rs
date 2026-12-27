#![allow(dead_code, unused_variables, unused_imports)]

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

/// Une tâche renvoyée par l'API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

/// Corps JSON attendu par `POST /todos`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateTodo {
    pub title: String,
}

/// État partagé entre tous les handlers via l'extracteur `State`.
///
/// `Arc<Mutex<Vec<Todo>>>` permet de cloner l'état pour chaque requête tout en
/// partageant la même liste (voir chapitres 15 et 18).
#[derive(Clone, Default)]
pub struct AppState {
    pub todos: Arc<Mutex<Vec<Todo>>>,
}

/// Construit le `Router` de l'application :
/// - `GET /health` -> 200 `"ok"`
/// - `POST /todos` (Json<CreateTodo>) -> 201 `Json<Todo>` ; titre vide -> 400
/// - `GET /todos` -> 200 `Json<Vec<Todo>>`
/// - `GET /todos/{id}` -> 200 `Json<Todo>` ou 404
/// - `DELETE /todos/{id}` -> 204 ou 404
pub fn app(state: AppState) -> Router {
    todo!()
}

/// Handler `GET /health` : renvoie 200 avec le body texte `"ok"`.
async fn health() -> &'static str {
    todo!()
}

/// Handler `POST /todos` :
/// - `title.trim().is_empty()` -> 400 ;
/// - sinon crée un `Todo` avec `id` auto-incrémenté à partir de 1
///   (`max(id) + 1`, donc jamais réutilisé après suppression), `done = false`,
///   et renvoie `(StatusCode::CREATED, Json(todo))`.
async fn create_todo(
    State(state): State<AppState>,
    Json(input): Json<CreateTodo>,
) -> Result<(StatusCode, Json<Todo>), StatusCode> {
    todo!()
}

/// Handler `GET /todos` : renvoie 200 avec la liste des tâches en JSON.
async fn list_todos(State(state): State<AppState>) -> Json<Vec<Todo>> {
    todo!()
}

/// Handler `GET /todos/{id}` : 200 avec le `Todo` s'il existe, 404 sinon.
async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Todo>, StatusCode> {
    todo!()
}

/// Handler `DELETE /todos/{id}` : 204 si la tâche a été supprimée, 404 sinon.
async fn delete_todo(State(state): State<AppState>, Path(id): Path<u64>) -> StatusCode {
    todo!()
}
