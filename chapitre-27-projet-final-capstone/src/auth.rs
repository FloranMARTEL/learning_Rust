use crate::error::AppError;
use axum::{extract::FromRequestParts, http::request::Parts};

/// Extracteur d'authentification : `AuthUser(claims.sub)`.
///
/// Lit `Authorization: Bearer <token>`, vérifie signature et expiration via
/// `decode_token` et rejette avec `AppError::Unauthorized` (401) sinon.
#[derive(Debug, Clone, PartialEq)]
pub struct AuthUser(pub String);

impl<S: Send + Sync> FromRequestParts<S> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        todo!()
    }
}

/// Clé secrète HS256 : lit `JWT_SECRET` ou utilise une valeur de développement.
pub fn secret_key() -> Vec<u8> {
    todo!()
}

/// Hache un mot de passe avec Argon2id et un sel aléatoire.
pub fn hash_password(password: &str) -> Result<String, String> {
    todo!()
}

/// Vérifie un mot de passe contre un hash Argon2 PHC.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, String> {
    todo!()
}

/// Crée un JWT HS256 valable 24 h pour `user_id`.
pub fn create_token(user_id: &str) -> Result<String, String> {
    todo!()
}

/// Décode un JWT HS256 et renvoie `claims.sub` (l'identifiant utilisateur).
pub fn decode_token(token: &str) -> Result<String, String> {
    todo!()
}
