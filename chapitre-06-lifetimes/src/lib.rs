#![allow(unused_variables)]

/// Retourne la plus longue des deux rÃ©fÃ©rences `&str`.
///
/// Contrat :
/// - `a` et `b` partagent une mÃªme durÃ©e de vie `'a` ; la rÃ©fÃ©rence retournÃ©e
///   est valide au moins aussi longtemps que `'a` ;
/// - la comparaison porte sur le nombre de **caractÃ¨res Unicode**
///   (`.chars().count()`) ;
/// - en cas d'Ã©galitÃ©, `a` est retournÃ©e.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// Extrait une vue sur `text` Ã  partir d'un index en octets.
///
/// Contrat :
/// - `start` est un index en **octets UTF-8** dans `text` ;
/// - `start` doit Ãªtre une frontiÃ¨re de caractÃ¨re valide (`str::is_char_boundary`),
///   c'est-Ã -dire `start <= text.len()` et non Ã  l'intÃ©rieur d'un caractÃ¨re
///   multi-octets ; sinon la fonction `panic!` ;
/// - la structure retournÃ©e emprunte `text` avec la durÃ©e de vie `'a`.
#[derive(Debug, Clone, PartialEq)]
pub struct Excerpt<'a> {
    pub text: &'a str,
    pub start: usize,
}

/// Construit un `Excerpt` Ã  partir de `text` et de l'index en octets `start`.
///
/// Contrat :
/// - `panic!` si `start` n'est pas une frontiÃ¨re UTF-8 valide de `text`
///   (y compris si `start > text.len()`) ;
/// - sinon retourne `Excerpt { text, start }`.
pub fn excerpt(text: &str, start: usize) -> Excerpt<'_> {
    todo!()
}

impl<'a> Excerpt<'a> {
    /// Retourne la sous-chaÃ®ne de `self.text` Ã  partir de `self.start`.
    ///
    /// Contrat :
    /// - retourne `&self.text[self.start..]` avec la durÃ©e de vie `'a` de la
    ///   chaÃ®ne empruntÃ©e par la structure (indÃ©pendante de l'emprunt `&self`) ;
    /// - `start` ayant Ã©tÃ© validÃ© Ã  la construction, le dÃ©coupage ne panique pas.
    pub fn content(&self) -> &'a str {
        todo!()
    }
}

/// Retourne le premier mot de `s`, ou `""` s'il n'y en a aucun.
///
/// Contrat :
/// - les whitespace initiaux sont ignorÃ©s (dÃ©coupage par `split_whitespace`) ;
/// - retourne `""` si `s` est vide ou ne contient que des whitespace ;
/// - la rÃ©fÃ©rence retournÃ©e est soit un emprunt de `s`, soit `""` (`&'static str`),
///   ce que l'Ã©lision de lifetimes permet d'exprimer.
pub fn first_or_empty(s: &str) -> &str {
    todo!()
}

/// Retourne le plus long prÃ©fixe commun Ã  `a` et `b`.
///
/// Contrat :
/// - comparaison **par caractÃ¨res Unicode** : le rÃ©sultat se termine toujours
///   sur une frontiÃ¨re UTF-8 valide dans `a` et dans `b` ;
/// - si aucun caractÃ¨re ne coÃ¯ncide (ou si l'une des chaÃ®nes est vide),
///   retourne `""` (emprunt de durÃ©e `'a`) ;
/// - si une chaÃ®ne est prÃ©fixe de l'autre, retourne la chaÃ®ne la plus courte.
pub fn common_prefix<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}
