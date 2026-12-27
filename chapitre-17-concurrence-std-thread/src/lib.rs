#![allow(unused_variables)]

/// Somme les valeurs en répartissant le travail sur au plus 4 threads.
///
/// Contrat :
/// - `values` vide -> `0` ;
/// - répartit `values` en au plus 4 chunks contigus, un thread par chunk ;
/// - retourne la somme exacte de tous les éléments.
pub fn sum_parallel(values: Vec<u64>) -> u64 {
    todo!()
}

/// Fait incrémenter un compteur partagé par `threads` threads, `increments` fois chacun.
///
/// Contrat :
/// - retourne `threads * increments` (sans perte de mise à jour) ;
/// - `threads == 0` ou `increments == 0` -> `0`.
pub fn concurrent_counters(threads: usize, increments: usize) -> usize {
    todo!()
}

/// Calcule `job * job` pour chaque job via un pool de `workers` threads.
///
/// Contrat :
/// - les résultats sont retournés **dans l'ordre d'entrée** de `jobs` ;
/// - `workers == 0` -> vecteur vide, même si `jobs` n'est pas vide ;
/// - `jobs` vide -> vecteur vide.
pub fn worker_pool(jobs: Vec<u64>, workers: usize) -> Vec<u64> {
    todo!()
}
