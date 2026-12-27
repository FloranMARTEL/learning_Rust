#![allow(dead_code, unused_variables, unused_imports)]

pub mod auth;
pub mod error;
pub mod model;
pub mod routes;
pub mod store;

use axum::Router;

/// Construit l'application complète (store SQLite en mémoire + routes).
///
/// `async` car l'initialisation du pool SQLite et des migrations est asynchrone.
pub async fn app() -> Router {
    todo!()
}
