#![allow(unused_variables)]

use std::collections::HashMap;

/// Compte la fréquence de chaque mot normalisé dans `text`.
///
/// Contrat :
/// - découpage par `text.split_whitespace()` ;
/// - chaque mot est passé en minuscules via `to_lowercase()`, puis nettoyé
///   avec `trim_matches(|c: char| !c.is_alphanumeric())` ;
/// - les mots devenus vides après normalisation sont ignorés ;
/// - les clés du `HashMap` résultant sont les mots normalisés, les valeurs
///   leur nombre d'occurrences.
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Retourne les `n` mots les plus fréquents de `text`.
///
/// Contrat :
/// - les fréquences sont calculées comme dans `word_frequencies` ;
/// - tri par fréquence **décroissante**, puis par mot **alphabétique croissant**
///   en cas d'égalité (ordre lexicographique des `String`) ;
/// - retourne les `n` premiers couples `(mot, fréquence)` ; si `n` dépasse le
///   nombre de mots distincts, tous les mots sont retournés.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}

/// Déduplique `v` en conservant la première occurrence de chaque valeur.
///
/// Contrat :
/// - retourne un `Vec<i32>` contenant chaque valeur distincte de `v`, dans
///   l'ordre de son **premier** index dans `v` ;
/// - ne modifie pas `v` (emprunt en lecture seule).
pub fn unique_preserve_order(v: &[i32]) -> Vec<i32> {
    todo!()
}

/// Somme des carrés des éléments de `v`.
///
/// Contrat :
/// - retourne `v[0]^2 + v[1]^2 + ...` en `i64` ;
/// - une slice vide donne `0` ;
/// - le calcul suit les règles habituelles de l'arithmétique `i64` (débordement
///   en debug, wrapping en release).
pub fn sum_of_squares(v: &[i64]) -> i64 {
    todo!()
}

/// Itérateur de décompte décroissant jusqu'à 0 inclus.
pub struct Countdown {
    pub current: i32,
}

impl Countdown {
    /// Construit un `Countdown` démarrant à `start`.
    ///
    /// Contrat :
    /// - le champ `current` est initialisé à `start` ;
    /// - si `start < 0`, l'itérateur ne produira aucun élément.
    pub fn new(start: i32) -> Self {
        todo!()
    }
}

impl Iterator for Countdown {
    type Item = i32;

    /// Produit `current`, `current - 1`, …, `0`, puis `None`.
    ///
    /// Contrat :
    /// - si `current < 0` avant l'appel, retourne `None` ;
    /// - sinon retourne `Some(valeur)` où `value` est la valeur courante, et
    ///   décrémente l'état d'une unité pour l'appel suivant ;
    /// - la valeur `0` est produite une fois, puis l'itérateur est épuisé.
    fn next(&mut self) -> Option<i32> {
        todo!()
    }
}

/// Construit la suite `[0, 1, ..., n - 1]` via un itérateur.
///
/// Contrat :
/// - retourne un `Vec<usize>` de longueur `n` contenant `0..n` ;
/// - `n == 0` retourne un vecteur vide.
pub fn increments(n: usize) -> Vec<usize> {
    todo!()
}
