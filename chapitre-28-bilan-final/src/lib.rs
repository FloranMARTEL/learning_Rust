#![allow(dead_code, unused_variables)]

/// Compte les réponses `true` d'une checklist d'autonomie.
///
/// Retourne `(nombre_de_true, answers.len())` ; slice vide -> `(0, 0)`.
pub fn checklist_score(answers: &[bool]) -> (usize, usize) {
    todo!()
}

/// Convertit un score en level de préparation, sur la base du pourcentage
/// `score / total` :
/// - `total == 0` -> `"a consolider"`
/// - `>= 80%` -> `"pret"`
/// - `>= 50%` -> `"en progression"`
/// - sinon -> `"a consolider"`
///
/// Comparaison en arithmétique entière (`score * 100 >= total * 80`,
/// `score * 100 >= total * 50`) : pas d'arrondi float.
pub fn readiness(score: usize, total: usize) -> &'static str {
    todo!()
}
