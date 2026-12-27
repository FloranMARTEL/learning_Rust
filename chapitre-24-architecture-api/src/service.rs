use crate::{
    error::{AppError, AppResult},
    model::{CreateTodo, ListResponse, Todo},
    repo::TodoRepo,
};
use uuid::Uuid;

/// Valide `input.title` (non vide après `trim()`), génère un nouvel UUID v4,
/// insère la tâche (`done = false`) via le dépôt et la renvoie.
pub fn create_todo(repo: &TodoRepo, input: CreateTodo) -> AppResult<Todo> {
    todo!()
}

/// Retourne toutes les tâches sous forme de `ListResponse { items, total }`.
pub fn list_todos(repo: &TodoRepo) -> AppResult<ListResponse<Todo>> {
    todo!()
}

/// Retourne la tâche `id`, ou `AppError::NotFound` si absente.
pub fn get_todo(repo: &TodoRepo, id: &str) -> AppResult<Todo> {
    todo!()
}

/// Supprime la tâche `id`, ou `AppError::NotFound` si absente.
pub fn delete_todo(repo: &TodoRepo, id: &str) -> AppResult<()> {
    todo!()
}
