#![allow(unused_variables)]

use crate::error::ReportError;

/// Une mesure nommée associée à une valeur numérique.
#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    pub name: String,
    pub value: f64,
}

/// Rapport composé d'un titre et d'une liste de métriques.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub title: String,
    pub metrics: Vec<Metric>,
}

impl Report {
    /// Crée un rapport vide avec un titre non vide.
    ///
    /// Contrat : `title.trim().is_empty()` -> `Err(ReportError::Empty)` ;
    /// sinon `Report { title: title.to_string(), metrics: Vec::new() }`.
    pub fn new(title: &str) -> Result<Report, ReportError> {
        todo!()
    }

    /// Ajoute une métrique au rapport.
    ///
    /// Contrat (ordre des vérifications) :
    /// - `name.trim().is_empty()` -> `Err(ReportError::Empty)` ;
    /// - `!value.is_finite()` -> `Err(ReportError::InvalidValue(value.to_string()))` ;
    /// - `self.metrics.len() >= 1000` -> `Err(ReportError::Overflow)` ;
    /// - sinon ajoute `Metric { name: name.to_string(), value }` et retourne `Ok(())`.
    pub fn add_metric(&mut self, name: &str, value: f64) -> Result<(), ReportError> {
        todo!()
    }

    /// Moyenne des valeurs des métriques.
    ///
    /// Contrat : `None` si `metrics` est vide, sinon `Some(somme / len)`.
    pub fn average(&self) -> Option<f64> {
        todo!()
    }

    /// Rend le rapport sous forme de texte.
    ///
    /// Contrat :
    /// - sans métrique : exactement `"# {title}\nmoyenne=NA"` ;
    /// - avec métriques : `"# {title}\n"`, puis pour chaque métrique
    ///   `"{name}={value:.2}\n"`, puis `"moyenne={avg:.2}"` (sans `\n` final).
    pub fn render(&self) -> String {
        todo!()
    }
}
