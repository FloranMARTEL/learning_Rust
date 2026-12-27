#![allow(unused_variables, unused_mut)]

/// Moyenne arithmétique des valeurs.
///
/// Contrat : `None` si `values` est vide, sinon `Some(sum / len)`.
pub fn mean(values: &[f64]) -> Option<f64> {
    todo!()
}

/// Plus grand diviseur commun de `a` et `b` (algorithme d'Euclide).
///
/// Contrat : `gcd(0, 0) == 0` ; `gcd(a, 0) == a` ; résultat toujours positif ou nul.
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    todo!()
}

/// Médiane des valeurs, supposées triées par ordre croissant.
///
/// Contrat :
/// - `None` si `values` est vide ;
/// - nombre impair -> la valeur centrale ;
/// - nombre pair -> moyenne des deux valeurs centrales ;
/// - trier une copie avant l'accès est également accepté (les tests utilisent
///   des entrées triées).
pub fn median(values: &[f64]) -> Option<f64> {
    todo!()
}
