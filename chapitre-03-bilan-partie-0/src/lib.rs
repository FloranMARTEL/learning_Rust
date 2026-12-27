#![allow(unused_variables)]

/// Rapport d'analyse d'un texte.
///
/// Champs :
/// - `lines` : nombre de lignes (`0` pour `""`).
/// - `words` : nombre de mots séparés par des whitespace Unicode.
/// - `chars` : nombre de caractères Unicode (scalaires), jamais d'octets.
/// - `longest_line` : longueur maximale en caractères Unicode d'une ligne,
///   `0` si le texte est vide ou si toutes les lignes sont vides.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
    pub longest_line: usize,
}

/// Calcule les quatre métriques d'un texte et les regroupe dans un `Report`.
///
/// Contrat :
/// - `lines`, `words` et `chars` suivent les mêmes règles que dans le
///   chapitre 1 (séparateurs `\n` / `\r\n`, whitespace Unicode, caractères
///   Unicode, `""` → `0` ligne).
/// - `longest_line` est la longueur en caractères Unicode de la plus longue
///   ligne, séparateurs de fin de ligne exclus ; vaut `0` pour `""` ou pour
///   un texte ne contenant que des séparateurs de ligne.
pub fn analyze(text: &str) -> Report {
    todo!()
}

impl Report {
    /// Formate le rapport en une chaîne de caractères exacte.
    ///
    /// Contrat :
    /// - Retourne exactement
    ///   `"lignes={lines} mots={words} chars={chars} max={longest_line}"`.
    /// - Aucun espace en trop, aucun accent, aucune ponctuation finale.
    pub fn format(&self) -> String {
        todo!()
    }
}

/// Retourne le couple `(minimum, maximum)` des valeurs finies d'une slice.
///
/// Contrat :
/// - Ignore les valeurs non finies (`NaN`, `+inf`, `-inf`) via `is_finite`.
/// - Retourne `None` si la slice est vide ou ne contient aucune valeur finie.
/// - Retourne `Some((min, max))` sinon ; une seule valeur finie donne
///   `Some((v, v))`.
pub fn stats(values: &[f64]) -> Option<(f64, f64)> {
    todo!()
}

/// Produit un rapport de températures converties en degrés Fahrenheit.
///
/// Contrat :
/// - Filtre les valeurs non finies (`!v.is_finite()`) ; si aucune valeur finie
///   n'est présente (slice vide, `NaN`, infinies), retourne `None`.
/// - Applique la conversion Celsius → Fahrenheit (`c * 9.0 / 5.0 + 32.0`) à
///   chaque valeur finie, puis calcule le minimum et le maximum des résultats.
/// - Retourne exactement `"min={min_f} max={max_f}"` avec une décimale
///   (`{:.1}` pour chaque borne).
pub fn temperature_report(celsius: &[f64]) -> Option<String> {
    todo!()
}
