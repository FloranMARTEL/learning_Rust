#![allow(unused_variables)]

/// Erreur produite lors de l'analyse d'une valeur numérique.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    /// Le champ à analyser est vide.
    #[error("champ vide")]
    Empty,
    /// La chaîne n'est pas un entier `i64` décimal valide.
    #[error("nombre invalide : {0}")]
    InvalidNumber(String),
    /// L'entier est en dehors de l'intervalle `1..=65535`.
    #[error("hors bornes : {0}")]
    OutOfRange(i64),
}

/// Erreur produite lors de la lecture d'une configuration `key=value`.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// Ligne mal formée ou clé inconnue : contient la ligne incriminée.
    #[error("ligne mal formee : {0}")]
    MalformedLine(String),
    /// Erreur de conversion d'un champ, propagée depuis `ParseError`.
    #[error(transparent)]
    Parse(#[from] ParseError),
}

/// Analyse un numéro de port strictement positif et inférieur ou égal à 65535.
///
/// Contrat :
/// - `s.trim().is_empty()` -> `Err(ParseError::Empty)` ;
/// - `s.trim()` n'est pas un entier `i64` valide ->
///   `Err(ParseError::InvalidNumber(s.to_string()))` (chaîne d'origine) ;
/// - entier `< 1` ou `> 65535` -> `Err(ParseError::OutOfRange(n))` ;
/// - sinon `Ok(n as u16)`.
pub fn parse_positive_port(s: &str) -> Result<u16, ParseError> {
    todo!()
}

/// Divise `a` par `b` en refusant le dénominateur nul.
///
/// Contrat :
/// - `b == 0.0` -> `Err(String::from("division par zero"))` ;
/// - sinon `Ok(a / b)`.
pub fn divide(a: f64, b: f64) -> Result<f64, String> {
    todo!()
}

/// Transforme un `Option<T>` en `Result` avec un message statique.
///
/// Contrat : `Some(v)` -> `Ok(v)`, `None` -> `Err(msg)`.
pub fn first_or_err<T>(opt: Option<T>, msg: &'static str) -> Result<T, &'static str> {
    todo!()
}

/// Lit une configuration `key=value` et extrait `host` et `port`.
///
/// Contrat :
/// - chaque ligne est rognée (`trim`) ; les lignes vides et celles commençant
///   par `#` sont ignorées ;
/// - séparation au premier `=` ; une ligne sans `=` ou dont la clé n'est ni
///   `host` ni `port` -> `Err(ConfigError::MalformedLine(ligne_rognée))` ;
/// - la valeur de `port` est analysée par `parse_positive_port` (les erreurs
///   sont converties en `ConfigError::Parse` via `?`) ;
/// - `host` manquant -> `Err(ConfigError::MalformedLine(String::from("host manquant")))` ;
/// - `port` manquant -> `Err(ConfigError::MalformedLine(String::from("port manquant")))` ;
/// - en cas de clés dupliquées, la dernière occurrence l'emporte ;
/// - succès -> `Ok((host, port))`.
pub fn read_config(input: &str) -> Result<(String, u16), ConfigError> {
    todo!()
}

/// Variante de `read_config` utilisant `anyhow` pour un binaire.
///
/// Contrat :
/// - mêmes entrées valides et invalides que `read_config` ;
/// - les erreurs sont enrichies via `anyhow::Context` avec le contexte
///   `"configuration invalide"` ;
/// - en cas d'erreur, `format!("{err:#}")` contient à la fois ce contexte et
///   la cause profonde (`"ligne mal formee"`, `"champ vide"`,
///   `"nombre invalide"` ou `"hors bornes"`).
pub fn read_config_anyhow(input: &str) -> anyhow::Result<(String, u16)> {
    todo!()
}
