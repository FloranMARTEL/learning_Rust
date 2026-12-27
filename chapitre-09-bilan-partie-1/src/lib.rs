#![allow(unused_variables)]

/// Niveau de sévérité d'une entrée de log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// Ligne de log analysée : un niveau et un message possédé.
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub level: Level,
    pub message: String,
}

/// Analyse une ligne de log à format strict.
///
/// Contrat :
/// - formats acceptés exactement : `"INFO: <msg>"`, `"WARN: <msg>"` et
///   `"ERROR: <msg>"` (préfixe sensible à la casse, suivi de `": "`) ;
/// - `message` est toute la sous-chaîne située **après** `": "` (sans trim
///   supplémentaire, les `": "` internes sont conservés) ;
/// - retourne `None` si le préfixe ne correspond pas, si `": "` est absent,
///   ou si le message résultant est vide (`""`) ;
/// - un message composé uniquement d'espaces n'est pas vide et est accepté.
pub fn parse_line(line: &str) -> Option<LogEntry> {
    todo!()
}

/// Compte les lignes valides par niveau.
///
/// Contrat :
/// - seules les lignes acceptées par `parse_line` sont comptées ;
/// - retourne `(info, warn, error)` dans cet ordre.
pub fn count_by_level(lines: &[&str]) -> (usize, usize, usize) {
    todo!()
}

/// Collecte les messages des lignes `ERROR` valides, dans leur ordre d'apparition.
///
/// Contrat :
/// - ignore les lignes invalides et les niveaux `INFO` / `WARN` ;
/// - retourne les messages possédés (`String`) dans l'ordre du slice.
pub fn error_messages(lines: &[&str]) -> Vec<String> {
    todo!()
}

/// Formate le récapitulatif des niveaux.
///
/// Contrat :
/// - compte les lignes valides comme `count_by_level` ;
/// - retourne exactement `"INFO={i} WARN={w} ERROR={e}"` (y compris pour un
///   slice vide : `"INFO=0 WARN=0 ERROR=0"`).
pub fn levels_summary(lines: &[&str]) -> String {
    todo!()
}
