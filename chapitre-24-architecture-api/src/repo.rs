use crate::model::Todo;
use std::sync::{Arc, Mutex};

/// Dépôt en mémoire partageable par clone (`Arc<Mutex<Vec<Todo>>>`).
#[derive(Clone, Default)]
pub struct TodoRepo {
    inner: Arc<Mutex<Vec<Todo>>>,
}

impl TodoRepo {
    /// Ajoute `todo` à la fin du dépôt et renvoie une copie de la ligne insérée.
    pub fn insert(&self, todo: Todo) -> Todo {
        todo!()
    }

    /// Renvoie une copie de toutes les tâches, dans l'ordre d'insertion.
    pub fn list(&self) -> Vec<Todo> {
        todo!()
    }

    /// Renvoie une copie de la tâche d'identifiant `id`, ou `None`.
    pub fn get(&self, id: &str) -> Option<Todo> {
        todo!()
    }

    /// Supprime la tâche d'identifiant `id` ; `true` si elle existait.
    pub fn delete(&self, id: &str) -> bool {
        todo!()
    }
}
