use serde::{Deserialize, Serialize};

/// Modèle de domaine d'une tâche, identifiée par un UUID en chaîne.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
}

/// Corps JSON de création d'une tâche.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateTodo {
    pub title: String,
}

/// Enveloppe générique d'une liste paginée ou comptée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListResponse<T> {
    pub items: Vec<T>,
    pub total: usize,
}
