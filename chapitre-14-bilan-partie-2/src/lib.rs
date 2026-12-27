#![allow(unused_variables)]

pub mod error;
pub mod report;

pub use error::ReportError;
pub use report::{Metric, Report};

/// Analyse un texte « titre + lignes `name=value` » en un `Report`.
///
/// Contrat :
/// - la première ligne est le titre, passé à `Report::new` ;
///   une entrée vide (`""`) -> `Err(ReportError::Empty)` ;
/// - chaque ligne suivante est rognée (`trim`) ; les lignes vides sont ignorées ;
/// - séparation au premier `=` ; clé et valeur sont rognées ;
/// - ligne sans `=` ou clé vide -> `Err(ReportError::InvalidValue(ligne_rognée))` ;
/// - valeur non convertible en `f64` -> `Err(ReportError::InvalidValue(valeur))` ;
/// - la métrique est ajoutée via `Report::add_metric`, dont les erreurs
///   (`Empty`, `InvalidValue` pour `NaN`/infinis, `Overflow`) sont propagées ;
/// - succès -> `Ok(report)`.
pub fn parse_metrics(input: &str) -> Result<Report, ReportError> {
    todo!()
}
