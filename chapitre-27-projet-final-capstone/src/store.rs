use crate::{
    error::{AppError, AppResult},
    model::{Task, TaskPage, User},
};
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

/// Utilisateur tel que stocké en base (avec le hash du mot de passe).
#[derive(Debug, Clone, PartialEq)]
pub struct StoredUser {
    pub id: String,
    pub email: String,
    pub password_hash: String,
}

/// Couche de persistance SQLite (une seule connexion pour `sqlite::memory:`).
#[derive(Clone)]
pub struct Store {
    pub pool: SqlitePool,
}

impl Store {
    /// Ouvre un pool sur `database_url` (max 1 connexion) et crée les tables
    /// `users` et `tasks` si elles n'existent pas.
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        todo!()
    }

    /// Raccourci pour `Self::new("sqlite::memory:")`.
    pub async fn in_memory() -> Result<Self, sqlx::Error> {
        todo!()
    }

    /// Insère un utilisateur (email unique) ; `Conflict` si l'email existe déjà.
    pub async fn insert_user(&self, email: &str, password_hash: &str) -> AppResult<User> {
        todo!()
    }

    /// Cherche un utilisateur par email.
    pub async fn find_user_by_email(&self, email: &str) -> AppResult<Option<StoredUser>> {
        todo!()
    }

    /// Insère une tâche pour `owner_id` (`done = 0`) et la retourne.
    pub async fn insert_task(&self, owner_id: &str, title: &str) -> AppResult<Task> {
        todo!()
    }

    /// Liste les tâches de `owner_id`, filtrées par `done` si présent, avec
    /// pagination (`page >= 1`, `limit >= 1`) ; `total` compte toutes les
    /// tâches correspondant au filtre avant pagination.
    pub async fn list_tasks(
        &self,
        owner_id: &str,
        done: Option<bool>,
        page: usize,
        limit: usize,
    ) -> AppResult<TaskPage> {
        todo!()
    }

    /// Cherche une tâche appartenant à `owner_id`.
    pub async fn find_task(&self, owner_id: &str, id: &str) -> AppResult<Option<Task>> {
        todo!()
    }

    /// Met à jour `title` et/ou `done` d'une tâche appartenant à `owner_id`.
    pub async fn update_task(
        &self,
        owner_id: &str,
        id: &str,
        title: Option<&str>,
        done: Option<bool>,
    ) -> AppResult<Option<Task>> {
        todo!()
    }

    /// Supprime une tâche appartenant à `owner_id` ; `true` si supprimée.
    pub async fn delete_task(&self, owner_id: &str, id: &str) -> AppResult<bool> {
        todo!()
    }
}
