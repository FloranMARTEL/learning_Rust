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
    if s.is_empty() {
        return 0;
    }

    let mut nb_l = 1;
    for c in s.chars() {
        if c == '\n' {
            nb_l += 1;
        }
    }

    if s.ends_with('\n') {
        nb_l -= 1;
    }

    return nb_l;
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
    let mut nb_word = 0;

    let mut word_start = false;

    const SPACE_CHARACTERS: [char; 4] = ['\n', ' ', '\t', '\r'];

    for c in s.chars() {
        if !SPACE_CHARACTERS.contains(&c) {
            word_start = true;
        } else if word_start && SPACE_CHARACTERS.contains(&c) {
            nb_word += 1;
            word_start = false;
        }
    }

    if word_start {
        nb_word += 1;
    }

    return nb_word;
}

/// Compte le nombre de caractères Unicode (scalaires) de `s`.
///
/// Contrat :
/// - Compte les caractères Unicode, jamais les octets UTF-8 : `"é"` vaut `1`,
///   `"🦀"` vaut `1`, alors qu'ils occupent respectivement `2` et `4` octets.
/// - Une chaîne vide vaut `0`.
/// - Un caractère accentué décomposé (`"e"` suivi de `"\u{301}"`) compte `2`.
pub fn char_count(s: &str) -> usize {
    let mut nb_c = 0;

    for c in s.chars() {
        nb_c += 1;
    }

    return nb_c;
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
    let lines = line_count(s);
    let words = word_count(s);
    let chars = char_count(s);

    return format!("{lines} lignes, {words} mots, {chars} caracteres");
}
