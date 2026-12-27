#![allow(dead_code, unused_variables, unused_imports)]

use sqlx::{sqlite::SqlitePoolOptions, FromRow, SqlitePool};

/// Crée un pool de connexions SQLite.
///
/// Contrat : `SqlitePoolOptions::new().max_connections(1).connect(database_url)`.
/// Limiter à une connexion est **essentiel** pour `sqlite::memory:` : chaque
/// connexion mémoire possède sa propre base isolée, donc avec plusieurs
/// connexions les migrations et les requêtes ne verraient pas les mêmes tables.
pub async fn create_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    todo!()
}

/// Crée la table `todos` si elle n'existe pas :
/// `id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0`.
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    todo!()
}

/// Ligne de la table `todos` mappée par `sqlx::FromRow`.
///
/// SQLite stocke `done` en `INTEGER` (0 ou 1) ; SQLx le convertit en `bool`.
#[derive(Debug, Clone, PartialEq, FromRow, serde::Serialize, serde::Deserialize)]
pub struct TodoRow {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

/// Insère une tâche (`done = 0`) et retourne la ligne complète avec son `id`
/// généré par AUTOINCREMENT.
pub async fn insert_todo(pool: &SqlitePool, title: &str) -> Result<TodoRow, sqlx::Error> {
    todo!()
}

/// Retourne toutes les tâches, dans l'ordre croissant de `id`.
pub async fn list_todos(pool: &SqlitePool) -> Result<Vec<TodoRow>, sqlx::Error> {
    todo!()
}

/// Retourne la tâche d'identifiant `id`, ou `None` si elle n'existe pas.
pub async fn find_todo(pool: &SqlitePool, id: i64) -> Result<Option<TodoRow>, sqlx::Error> {
    todo!()
}

/// Supprime la tâche d'identifiant `id` et retourne `true` si au moins une
/// ligne a été supprimée, `false` sinon.
pub async fn delete_todo(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    todo!()
}
