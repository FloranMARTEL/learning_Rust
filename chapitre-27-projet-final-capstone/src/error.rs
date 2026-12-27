use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Erreur uniforme de l'API capstone.
#[derive(Debug, Clone, PartialEq)]
pub enum AppError {
    /// Entrée invalide ou pagination hors bornes -> 400.
    BadRequest(String),
    /// Token absent, invalide ou expiré -> 401.
    Unauthorized,
    /// Ressource absente ou appartenant à un autre utilisateur -> 404.
    NotFound,
    /// Email déjà enregistré -> 409.
    Conflict(String),
    /// Erreur interne -> 500.
    Internal(String),
}

impl IntoResponse for AppError {
    /// Mapping unique : 400 / 401 / 404 / 409 / 500 avec `{"error": "..."}`.
    fn into_response(self) -> Response {
        todo!()
    }
}

pub type AppResult<T> = Result<T, AppError>;
