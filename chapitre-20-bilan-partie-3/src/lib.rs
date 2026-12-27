#![allow(unused_variables, dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Magasin partagé de compteurs par clé, protégé par `Arc<Mutex<...>>`.
#[derive(Debug, Clone, Default)]
pub struct SharedStore {
    inner: Arc<Mutex<HashMap<String, u64>>>,
}

impl SharedStore {
    /// Crée un magasin vide.
    pub fn new() -> Self {
        todo!()
    }

    /// Ajoute `amount` au compteur associé à `key` (crée l'entrée si absente).
    pub fn add(&self, key: &str, amount: u64) {
        todo!()
    }

    /// Retourne une copie indépendante de l'état courant.
    pub fn snapshot(&self) -> HashMap<String, u64> {
        todo!()
    }
}

/// Traite chaque batch dans une tâche `tokio::spawn` via `Arc<SharedStore>`.
///
/// Contrat :
/// - agrège les montants par clé sur tous les batches ;
/// - retourne la snapshot finale ;
/// - `batches` vide ou batches vides -> `HashMap` vide.
pub async fn aggregate_batches(batches: Vec<Vec<(String, u64)>>) -> HashMap<String, u64> {
    todo!()
}

/// Retourne les `n` premières clés triées par valeur décroissante puis
/// ordre alphabétique croissant.
///
/// Contrat :
/// - `n == 0` -> vecteur vide ;
/// - tri : montant décroissant, puis clé croissante (Ord sur `String`) ;
/// - si `n` dépasse le nombre de clés, retourne toutes les clés disponibles.
pub fn top_keys(store: &SharedStore, n: usize) -> Vec<String> {
    todo!()
}
