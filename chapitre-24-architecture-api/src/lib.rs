#![allow(dead_code, unused_variables, unused_imports)]

pub mod error;
pub mod model;
pub mod repo;
pub mod routes;
pub mod service;

use axum::Router;

/// Construit l'application complète avec un dépôt en mémoire neuf.
///
/// Équivalent à `routes::router(TodoRepo::default())`.
pub fn app() -> Router {
    todo!()
}
