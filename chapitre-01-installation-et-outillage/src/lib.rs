#![allow(unused_variables)]

/// Compte le nombre de lignes de `s`.
///
/// Contrat :
/// - Retourne `0` pour une chaîne vide `""`.
/// - Sinon, retourne le nombre de lignes telles que les séparateurs de ligne
///   soient `\n` ou `\r\n` (le séparateur final éventuel ne crée pas de ligne
///   supplémentaire).
/// - Une chaîne composée uniquement d'un séparateur de ligne compte `1` ligne
///   (vide).
pub fn line_count(s: &str) -> usize {
    todo!()
}

/// Compte le nombre de mots de `s`.
///
/// Contrat :
/// - Un mot est une suite maximale de caractères non séparés par un espace
///   Unicode (whitespace : espace, tabulation, `\n`, `\r`, etc.).
/// - Les séparateurs consécutifs sont fusionnés ; les séparateurs en début et
///   en fin de chaîne sont ignorés.
/// - Retourne `0` pour `""` ou une chaîne ne contenant que des whitespace.
pub fn word_count(s: &str) -> usize {
    todo!()
}

/// Compte le nombre de caractères Unicode (scalaires) de `s`.
///
/// Contrat :
/// - Compte les caractères Unicode, jamais les octets UTF-8 : `"é"` vaut `1`,
///   `"🦀"` vaut `1`, alors qu'ils occupent respectivement `2` et `4` octets.
/// - Une chaîne vide vaut `0`.
/// - Un caractère accentué décomposé (`"e"` suivi de `"\u{301}"`) compte `2`.
pub fn char_count(s: &str) -> usize {
    todo!()
}

/// Produit un résumé formaté de `s`.
///
/// Contrat :
/// - Retourne exactement `"{lines} lignes, {words} mots, {chars} caracteres"`
///   où `lines`, `words` et `chars` sont respectivement les résultats de
///   `line_count(s)`, `word_count(s)` et `char_count(s)`.
/// - Pour `""`, retourne `"0 lignes, 0 mots, 0 caracteres"`.
/// - Aucun accent ni ponctuation supplémentaire.
pub fn summary(s: &str) -> String {
    todo!()
}
