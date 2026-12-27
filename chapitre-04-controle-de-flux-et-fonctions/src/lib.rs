#![allow(unused_variables)]

/// Retourne la chaîne associée à `n` selon la règle FizzBuzz.
///
/// Contrat :
/// - `"fizzbuzz"` si `n` est divisible par 15 ;
/// - `"fizz"` si `n` est divisible par 3 ;
/// - `"buzz"` si `n` est divisible par 5 ;
/// - `n.to_string()` sinon ; en particulier `n == 0` donne `"0"` (les règles
///   de divisibilité ne s'appliquent qu'à `n > 0`).
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// Borne `value` dans l'intervalle fermé `[min, max]`.
///
/// Contrat :
/// - `assert!(min <= max)` : panique si l'intervalle est invalide ;
/// - retourne `min` si `value < min`, `max` si `value > max`, sinon `value`.
pub fn clamp(value: i32, min: i32, max: i32) -> i32 {
    todo!()
}

/// Calcule le n-ième terme de la suite de Fibonacci.
///
/// Contrat :
/// - `f(0) == 0`, `f(1) == 1`, `f(n) = f(n - 1) + f(n - 2)` ;
/// - chaque addition utilise `saturating_add`, si bien que pour `n >= 94` le
///   résultat est `u64::MAX` (aucun débordement ni panique).
pub fn fibonacci(n: u32) -> u64 {
    todo!()
}

/// Somme des entiers pairs strictement inférieurs à `limit`.
///
/// Contrat :
/// - retourne la somme de `0, 2, 4, ...` tant que la valeur est `< limit` ;
/// - `limit == 0` ou `limit == 1` donnent `0` ;
/// - le retour est un `u64`, la somme restant bornée pour tout `u32`.
pub fn sum_even_below(limit: u32) -> u64 {
    todo!()
}

/// Extrait le préfixe de `s` situé avant le premier caractère whitespace.
///
/// Contrat :
/// - retourne `&s[..i]` où `i` est l'index en octets du premier caractère
///   pour lequel `char::is_whitespace` est vrai ;
/// - si `s` ne contient aucun whitespace, retourne `s` entièrement ;
/// - si `s` commence par un whitespace (ou est vide), retourne `""`.
pub fn first_word(s: &str) -> &str {
    todo!()
}
