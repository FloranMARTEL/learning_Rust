#![allow(dead_code, unused_variables, unused_imports)]

use serde::{Deserialize, Serialize};

/// Claims (revendications) d'un JWT signé en HS256.
///
/// - `sub` : identifiant du sujet (utilisateur) ;
/// - `role` : rôle (`"admin"`, `"user"`, …) ;
/// - `exp` : timestamp UNIX (secondes) d'expiration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
}

/// Hache un mot de passe avec Argon2id et un sel aléatoire, au format PHC
/// (`$argon2id$v=19$...`). Le même mot de passe produit deux hashes différents.
pub fn hash_password(password: &str) -> Result<String, String> {
    todo!()
}

/// Vérifie `password` contre un hash PHC Argon2 ; `Ok(false)` si le mot de
/// passe est faux, `Err(...)` si le hash est invalide.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, String> {
    todo!()
}

/// Signe un JWT HS256 contenant `Claims { sub: user_id, role, exp: now + ttl_seconds }`.
pub fn create_jwt(
    user_id: &str,
    role: &str,
    secret: &[u8],
    ttl_seconds: u64,
) -> Result<String, String> {
    todo!()
}

/// Vérifie la signature HS256 et l'expiration d'un JWT, puis retourne ses
/// `Claims` ; toute erreur (signature, format, expiration) devient `Err(String)`.
pub fn decode_jwt(token: &str, secret: &[u8]) -> Result<Claims, String> {
    todo!()
}

/// Autorise l'accès si `role == "admin"` (tout est autorisé) ou si
/// `role == required`.
pub fn role_allowed(role: &str, required: &str) -> bool {
    todo!()
}
