#![allow(unused_variables)]

/// Configuration d'un service, réexportée à la racine de la crate.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub verbose: bool,
}

/// Analyse une configuration `key=value`.
///
/// Contrat :
/// - chaque ligne est rognée (`trim`) ; les lignes vides et celles commençant
///   par `#` sont ignorées ;
/// - séparation au premier `=` ; clé et valeur sont rognées ;
/// - clés reconnues : `host` (chaîne), `port` (entier `u16`), `verbose`
///   (exactement `"true"` ou `"false"`, sensible à la casse) ;
/// - clé inconnue, ligne sans `=`, port invalide ou verbose invalide ->
///   `Err(String)` (message libre) ;
/// - clés absentes -> valeurs par défaut : `host = "localhost"`,
///   `port = 8080`, `verbose = false` ;
/// - clés dupliquées : la dernière occurrence l'emporte.
pub fn parse(input: &str) -> Result<Config, String> {
    todo!()
}
