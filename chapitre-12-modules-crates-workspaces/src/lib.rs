#![allow(unused_variables)]

pub mod config;
pub mod math;

pub use config::Config;

/// Calcule la moyenne des données, indépendamment de `cfg.verbose`.
///
/// Contrat : retourne exactement `math::mean(data)` ; le champ `verbose` de
/// `cfg` n'influence ni la valeur retournée ni les effets de la fonction
/// (aucun affichage, aucun `eprintln!`).
pub fn compute(cfg: &Config, data: &[f64]) -> Option<f64> {
    todo!()
}
