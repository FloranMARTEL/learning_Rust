#![allow(unused_variables)]

/// Erreurs possibles lors de la construction ou de la manipulation d'un rapport.
#[derive(Debug, PartialEq, Eq)]
pub enum ReportError {
    /// Titre ou nom de métrique vide.
    Empty,
    /// Valeur invalide : contient la représentation de la valeur en cause.
    InvalidValue(String),
    /// Le rapport a atteint le nombre maximal de 1000 métriques.
    Overflow,
}

impl std::fmt::Display for ReportError {
    /// Contrat :
    /// - `Empty` -> `"champ vide"` ;
    /// - `InvalidValue(v)` -> `"valeur invalide : {v}"` ;
    /// - `Overflow` -> `"trop de metriques"`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
