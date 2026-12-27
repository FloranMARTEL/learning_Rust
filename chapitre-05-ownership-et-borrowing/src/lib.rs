#![allow(unused_variables)]

/// Prend possession de `s`, puis retourne une nouvelle chaîne formatée.
///
/// Contrat :
/// - `s` est déplacée (_move_) dans la fonction : l'appelant ne peut plus
///   utiliser la variable d'origine après l'appel ;
/// - retourne `format!("{}!", s)` (le `!` est ajouté à la fin).
pub fn take_and_return(s: String) -> String {
    todo!()
}

/// Mesure la longueur de `s` sans prendre possession de la chaîne.
///
/// Contrat :
/// - emprunte `s` via `&str` : l'appelant conserve sa `String` ;
/// - retourne `s.chars().count()`, c'est-à-dire le nombre de caractères
///   Unicode (et non le nombre d'octets UTF-8).
pub fn borrow_len(s: &str) -> usize {
    todo!()
}

/// Ajoute `suffix` à la fin de `target` en place.
///
/// Contrat :
/// - `target` est empruntée mutablement (`&mut String`) ;
/// - après l'appel, `target` contient son contenu initial suivi de `suffix` ;
/// - `suffix` est seulement empruntée (`&str`) et reste utilisable.
#[allow(clippy::ptr_arg)]
pub fn append_mut(target: &mut String, suffix: &str) {
    todo!()
}

/// Retourne la plus longue des deux chaînes, en prenant possession des deux.
///
/// Contrat :
/// - `a` et `b` sont toutes deux déplacées dans la fonction ;
/// - la comparaison porte sur le nombre de **caractères Unicode**
///   (`.chars().count()`) ;
/// - en cas d'égalité, `a` est retournée ;
/// - la chaîne non retournée est détruite à la sortie de la fonction.
pub fn longest_string(a: String, b: String) -> String {
    todo!()
}

/// Consomme `v` et ne conserve que les éléments supérieurs ou égaux à `min`.
///
/// Contrat :
/// - `v` est déplacée (_move_) dans la fonction : l'appelant ne peut plus
///   l'utiliser après l'appel ;
/// - retourne un nouveau `Vec<i32>` contenant, dans le même ordre, les
///   éléments `x >= min` ;
/// - une slice vide ou un seuil supérieur à tous les éléments donne `vec![]`.
pub fn filter_owned(v: Vec<i32>, min: i32) -> Vec<i32> {
    todo!()
}

/// Trie `v` par ordre croissant en place, sans allocation.
///
/// Contrat :
/// - `v` est empruntée mutablement sous forme de slice `&mut [i32]` ;
/// - après l'appel, les éléments sont ordonnés croissamment ;
/// - aucun `Vec` ni tampon supplémentaire n'est alloué.
pub fn sort_in_place(v: &mut [i32]) {
    todo!()
}

/// Construit une `String` possédée à partir de `s`, puis retourne une copie
/// et sa longueur.
///
/// Contrat :
/// - crée une `String` possédée depuis l'emprunt `s` ;
/// - retourne `(copie, longueur)` où `copie` est un clone indépendant de la
///   `String` construite et `longueur == s.chars().count()` (caractères
///   Unicode, comme dans `borrow_len`) ;
/// - l'appelant peut modifier `copie` sans affecter `s`.
pub fn clone_and_consume(s: &str) -> (String, usize) {
    todo!()
}
