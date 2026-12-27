#![allow(dead_code, unused_variables)]

use serde::{Deserialize, Serialize};

/// Représentation JSON d'un utilisateur renvoyée par l'API.
///
/// Contrat :
/// - sérialise en JSON avec les clés `id`, `name`, `email` (`camelCase`) ;
/// - `#[serde(rename_all = "camelCase")]` garantit le format même si un champ
///   multi-mots est ajouté plus tard ;
/// - dérive `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: u64,
    pub name: String,
    pub email: String,
}

/// Corps JSON attendu pour créer un utilisateur (`name` et `email`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

/// Erreurs métier de l'API, mappables vers un code HTTP.
#[derive(Debug, Clone, PartialEq)]
pub enum ApiError {
    /// Requête invalide (champ manquant, ID illégal, etc.) -> 400.
    BadRequest(String),
    /// Ressource absente -> 404.
    NotFound,
    /// Conflit (par exemple email déjà utilisé) -> 409.
    Conflict(String),
}

impl ApiError {
    /// Retourne le code de statut HTTP associé :
    /// `BadRequest` -> 400, `NotFound` -> 404, `Conflict` -> 409.
    pub fn status_code(&self) -> u16 {
        todo!()
    }

    /// Retourne un objet JSON `{"error": "..."}` décrivant l'erreur.
    ///
    /// Le message de `BadRequest(msg)` / `Conflict(msg)` est `msg` ;
    /// `NotFound` produit un message non vide.
    pub fn error_body(&self) -> serde_json::Value {
        todo!()
    }
}

/// Valide un `CreateUser` :
/// - `name` vide (ou uniquement des espaces) -> `ApiError::BadRequest` ;
/// - `email` sans caractère `'@'` -> `ApiError::BadRequest` ;
/// - sinon `Ok(())`.
pub fn validate_create(input: &CreateUser) -> Result<(), ApiError> {
    todo!()
}

/// Sérialise un `UserDto` en chaîne JSON via `serde_json::to_string`.
pub fn user_to_json(user: &UserDto) -> String {
    todo!()
}

/// Désérialise une chaîne JSON en `UserDto` via `serde_json::from_str`.
pub fn user_from_json(s: &str) -> Result<UserDto, serde_json::Error> {
    todo!()
}

/// Convertit un paramètre de chemin en identifiant `u64`.
///
/// Contrat : une chaîne non numérique, négative, ou `"0"` produit
/// `ApiError::BadRequest` ; sinon `Ok(id)` avec `id >= 1`.
pub fn parse_id_param(s: &str) -> Result<u64, ApiError> {
    todo!()
}
