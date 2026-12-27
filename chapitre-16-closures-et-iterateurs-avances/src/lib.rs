#![allow(unused_variables)]

/// Applique `f` à chaque élément de `values` et retourne les résultats dans l'ordre.
///
/// Contrat :
/// - `values` vide -> vecteur vide ;
/// - `f` reçoit chaque `i32` par valeur dans le même ordre.
pub fn apply_all<F>(values: &[i32], f: F) -> Vec<i32>
where
    F: Fn(i32) -> i32,
{
    todo!()
}

/// Retourne une closure qui ajoute `n` à son argument.
///
/// Contrat : `make_adder(n)(x) == n + x`.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |_x: i32| -> i32 { todo!() }
}

/// Joint les chaînes de `iter` avec `", "`.
///
/// Contrat :
/// - itérateur vide -> `""` ;
/// - un seul élément -> cet élément, sans séparateur ;
/// - conserve l'ordre de l'itérateur.
pub fn fold_strings<I>(iter: I) -> String
where
    I: IntoIterator<Item = String>,
{
    todo!()
}

/// Parse chaque chaîne en `i32` via un itérateur et `collect`.
///
/// Contrat :
/// - retourne `Ok(vec)` dans l'ordre si tout est valide ;
/// - s'arrête à la première erreur de parsing et retourne `Err(ParseIntError)` ;
/// - slice vide -> `Ok(vec![])`.
pub fn collect_results(inputs: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    todo!()
}

/// Trie puis dédoublonne les éléments de `iter`.
///
/// Contrat :
/// - retourne un `Vec<i32>` en ordre croissant sans doublons ;
/// - itérateur vide -> vecteur vide.
pub fn unique_sorted<I>(iter: I) -> Vec<i32>
where
    I: IntoIterator<Item = i32>,
{
    todo!()
}

/// Additionne les éléments de `a` et `b` deux à deux.
///
/// Contrat :
/// - `a.iter().zip(b.iter()).map(|(x, y)| x + y)` ;
/// - s'arrête au plus court des deux slices.
pub fn sum_pairs(a: &[i32], b: &[i32]) -> Vec<i32> {
    todo!()
}
