#![allow(unused_variables)]

/// Attend `ms` millisecondes puis retourne `value`.
///
/// Contrat : `tokio::time::sleep(Duration::from_millis(ms)).await` puis `value`.
pub async fn delayed_value(ms: u64, value: u32) -> u32 {
    todo!()
}

/// Lance un `delayed_value(10, v)` par élément dans une tâche `tokio::spawn`.
///
/// Contrat :
/// - retourne les résultats **dans l'ordre d'entrée** de `values` ;
/// - `values` vide -> vecteur vide.
pub async fn fetch_all(values: Vec<u32>) -> Vec<u32> {
    todo!()
}

/// Course entre `delayed_value(50, value)` et un délai maximal `ms`.
///
/// Contrat :
/// - `Some(value)` si `delayed_value` se termine avant `ms` ;
/// - `None` si le timeout expire d'abord.
pub async fn race_or_timeout(ms: u64, value: u32) -> Option<u32> {
    todo!()
}

/// Envoie `inputs` dans un canal `mpsc`, un consumer spawné calcule `v * 2`.
///
/// Contrat :
/// - retourne les résultats **dans l'ordre d'entrée** ;
/// - `inputs` vide -> vecteur vide.
pub async fn channel_pipeline(inputs: Vec<u32>) -> Vec<u32> {
    todo!()
}
