use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Erreur uniforme de toute l'API.
#[derive(Debug, Clone, PartialEq)]
pub enum AppError {
    /// Données invalides -> 400.
    BadRequest(String),
    /// Ressource absente -> 404.
    NotFound,
    /// Erreur inattendue interne -> 500.
    Internal(String),
}

impl IntoResponse for AppError {
    /// Mapping unique vers un statut HTTP et un corps JSON `{"error": "..."}` :
    /// `BadRequest` -> 400, `NotFound` -> 404, `Internal` -> 500.
    fn into_response(self) -> Response {
        todo!()
    }
}

/// Alias de `Result` utilisé par la couche service et les handlers.
pub type AppResult<T> = Result<T, AppError>;
