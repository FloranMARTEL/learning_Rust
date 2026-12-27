#![allow(unused_variables)]

/// Normalise une chaîne : rognage, minuscules et runs de whitespace réduits.
///
/// Contrat :
/// - rogner les espaces de début et de fin (`trim`) ;
/// - passer en minuscules (`to_lowercase`, Unicode) ;
/// - remplacer chaque suite contiguë de caractères `char::is_whitespace`
///   par un unique `' '` ;
/// - entrée vide ou composée uniquement de whitespace -> `""`.
pub fn normalize(s: &str) -> String {
    todo!()
}

/// Taille minimale d'un morceau pour répartir `total` éléments en `chunks` lots.
///
/// Contrat :
/// - `chunks == 0` -> `Err(String::from("zero chunks"))` ;
/// - sinon `Ok(total / chunks + usize::from(total % chunks != 0))`.
pub fn chunk_size(total: usize, chunks: usize) -> Result<usize, String> {
    todo!()
}

/// Indique si une chaîne est un palindrome, sans tenir compte de la casse
/// ni des caractères non alphanumériques.
///
/// Contrat :
/// - ne conserver que les caractères `char::is_alphanumeric`, après passage
///   en minuscules (`to_lowercase`) ;
/// - comparer la suite obtenue à son inverse ;
/// - chaîne sans aucun caractère alphanumérique -> `true`.
pub fn is_palindrome(s: &str) -> bool {
    todo!()
}

/// Calcule la factorielle de `n` dans les limites d'un `u64`.
///
/// Contrat :
/// - `n > 20` -> `None` (21! dépasse `u64::MAX`) ;
/// - sinon `Some(n!)`, avec `0! == 1` et `1! == 1`.
pub fn factorial(n: u32) -> Option<u64> {
    todo!()
}
