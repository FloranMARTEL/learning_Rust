#![allow(unused_variables)]

/// Cycle de vie d'un article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Draft,
    Published,
    Archived,
}

/// Article possédant un titre, un statut et un compteur de vues.
#[derive(Debug, Clone, PartialEq)]
pub struct Article {
    pub title: String,
    pub status: Status,
    pub views: u64,
}

/// Fait avancer un statut d'un cran dans le cycle.
///
/// Contrat :
/// - `Draft` → `Published` ;
/// - `Published` → `Archived` ;
/// - `Archived` → `Archived` (état terminal, idempotent).
pub fn next_status(s: Status) -> Status {
    todo!()
}

/// Indique si l'article est au statut publié.
///
/// Contrat :
/// - retourne `true` uniquement si `a.status == Status::Published` ;
/// - `a` est seulement empruntée (`&Article`).
pub fn is_published(a: &Article) -> bool {
    todo!()
}

/// Convertit une chaîne en `Status`, insensiblement à la casse ASCII.
///
/// Contrat :
/// - `"draft"` → `Some(Status::Draft)` ;
/// - `"published"` → `Some(Status::Published)` ;
/// - `"archived"` → `Some(Status::Archived)` ;
/// - comparaison insensible à la casse (`eq_ignore_ascii_case`) ;
/// - toute autre chaîne (y compris vide ou avec des espaces) → `None`.
pub fn parse_status(s: &str) -> Option<Status> {
    todo!()
}

/// Formate un résumé lisible d'un article.
///
/// Contrat :
/// - retourne exactement `"{title} [{status:?}] {views} vues"`, où
///   `{status:?}` est la représentation `Debug` du `Status`
///   (`"Draft"`, `"Published"` ou `"Archived"`).
pub fn summarize(a: &Article) -> String {
    todo!()
}

/// Extrait la valeur d'un `Option<i32>` avec une valeur par défaut.
///
/// Contrat :
/// - `Some(v)` → `v` ;
/// - `None` → `0` ;
/// - `o` est consommée par valeur (`Copy` ici, donc l'appelant la conserve).
pub fn unwrap_or_default(o: Option<i32>) -> i32 {
    todo!()
}

/// Retourne le libellé français d'un statut.
///
/// Contrat :
/// - `Status::Draft` → `"Brouillon"` ;
/// - `Status::Published` → `"Publié"` ;
/// - `Status::Archived` → `"Archivé"`.
pub fn status_label(s: &Status) -> &'static str {
    todo!()
}
