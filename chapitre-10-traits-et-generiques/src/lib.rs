#![allow(unused_variables)]

/// Capacité d'une valeur à être résumée par une chaîne de caractères.
pub trait Summary {
    /// Retourne le résumé de la valeur.
    fn summary(&self) -> String;
}

/// Article identifié par un titre et un corps de texte.
#[derive(Debug, Clone)]
pub struct Article {
    pub title: String,
    pub body: String,
}

/// Message court émis par un utilisateur.
#[derive(Debug, Clone)]
pub struct Tweet {
    pub username: String,
    pub text: String,
}

impl Summary for Article {
    /// Contrat : retourne exactement `"{title}: {body}"`.
    fn summary(&self) -> String {
        todo!()
    }
}

impl Summary for Tweet {
    /// Contrat : retourne exactement `"@{username}: {text}"`.
    fn summary(&self) -> String {
        todo!()
    }
}

/// Résume chaque élément dans le même ordre que `items`.
///
/// Contrat :
/// - applique `Summary::summary` à chaque élément de `items` ;
/// - retourne les résumés dans l'ordre du slice ;
/// - slice vide -> vecteur vide.
pub fn summarize_all<T: Summary>(items: &[T]) -> Vec<String> {
    todo!()
}

/// Retourne le plus grand élément du slice, ou `None` s'il est vide.
///
/// Contrat :
/// - `None` si `list` est vide ;
/// - sinon `Some(max)` où `max` est le plus grand élément selon `PartialOrd` ;
/// - aucun ordre total n'est exigé (les valeurs `NaN` ne sont pas comparables).
pub fn largest<T: PartialOrd + Copy>(list: &[T]) -> Option<T> {
    todo!()
}

/// Additionne deux valeurs du même type.
///
/// Contrat : retourne `a + b` via `std::ops::Add<Output = T>`.
pub fn pair_sum<T: std::ops::Add<Output = T> + Copy>(a: T, b: T) -> T {
    todo!()
}

/// Formate une valeur affichable.
///
/// Contrat : retourne exactement `format!("{value}")` (via `Display`, pas `Debug`).
pub fn describe(value: &dyn std::fmt::Display) -> String {
    todo!()
}

/// Concatène les résumés d'objets traités dynamiquement.
///
/// Contrat :
/// - appelle `summary()` sur chaque élément dans l'ordre ;
/// - joint les chaînes avec `" | "` (un séparateur entre deux résumés) ;
/// - slice vide -> chaîne vide `""`.
pub fn concat_summaries(items: &[&dyn Summary]) -> String {
    todo!()
}
