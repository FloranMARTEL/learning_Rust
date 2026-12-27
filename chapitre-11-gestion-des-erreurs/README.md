# Chapitre 11 — Gestion des erreurs

En Go, les erreurs sont des valeurs retournées (`if err != nil`). En C, on
utilise des codes de retour ou `errno`. En Java/Kotlin/Python/JS/PHP, on
lance des exceptions (`try`/`catch`). Rust choisit une troisième voie : les
erreurs **récupérables** sont encodées dans le type `Result<T, E>`, et les
erreurs **irrécupérables** provoquent un `panic!`.

## 1. `Result<T, E>` et `Option<T>`

```rust
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Le compilateur impose de traiter les deux variantes : il n'existe pas
d'exception non déclarée qui remonte silencieusement la pile d'appels. C'est
l'équivalent du `if err != nil` de Go, mais vérifié à la compilation par le
type de retour.

`Option<T>` (`Some(T)` / `None`) représente une **absence**, `Result<T, E>`
une **erreur avec information**. On convertit l'un en l'autre avec :

- `opt.ok_or(err)` : `Some(v)` -> `Ok(v)`, `None` -> `Err(err)` (évalue `err` toujours) ;
- `opt.ok_or_else(|| construire_err())` : idem, mais construction paresseuse ;
- `res.ok()` : ignore le détail de l'erreur et retourne `Option<T>` ;
- `map_err(|e| ...)` : transforme le type d'erreur `E` en `E2` ;
- `map(|v| ...)` : transforme la valeur de `Ok` (ou `Some`) ;
- `unwrap_or_else(|e| ...)` : fournit une valeur de repli à partir de l'erreur.

## 2. L'opérateur `?`

`?` s'applique à un `Result` (ou un `Option`) :

- `Ok(v)` -> extrait `v` et continue ;
- `Err(e)` -> **retourne immédiatement** `Err(From::from(e))` depuis la fonction.

C'est le mécanisme clé qui remplace `if err != nil { return err }` en Go et
les `try/catch` en Java. La conversion `From::from(e)` explique pourquoi une
fonction peut propager plusieurs types d'erreurs vers un type unique (par
exemple `Box<dyn Error>`, `anyhow::Error` ou un enum avec `#[from]`).

```rust
fn lire_port(texte: &str) -> Result<u16, ParseIntError> {
    let port = texte.trim().parse::<u16>()?;
    Ok(port)
}
```

> `?` ne fonctionne que dans une fonction qui retourne `Result` (ou `Option`,
> `Try` plus généralement). Dans `main`, on peut écrire
> `fn main() -> Result<(), Box<dyn std::error::Error>>` : le retour de `main`
> est affiché proprement en cas d'erreur, sans `unwrap()`.

## 3. Erreurs typées avec `thiserror`

Dans une **bibliothèque**, on définit des enums d'erreur explicites :
l'appelant peut faire un `match` sur les variantes et réagir finement. La
crate `thiserror` génère automatiquement `Display` et `std::error::Error` à
partir d'attributs `#[error("...")]` :

```rust
#[derive(Debug, thiserror::Error)]
pub enum ExempleError {
    #[error("champ vide")]
    Empty,
    #[error("nombre invalide : {0}")]
    InvalidNumber(String),
    #[error(transparent)]
    Source(#[from] AutreError),
}
```

- `{0}` référence le premier champ tuple, `{nom}` un champ nommé ;
- `#[error(transparent)]` délègue `Display` et `source()` à l'erreur contenue ;
- `#[from]` génère `impl From<AutreError> for ExempleError`, ce qui rend `?`
  utilisable directement.

C'est l'analogue d'un enum d'erreurs typées en Kotlin/Java (ou d'un
`errors.Is` / type custom en Go), mais sans boilerplate.

## 4. `anyhow` pour les binaires

Dans un **binaire** (CLI, service), l'appelant final ne va pas faire de `match`
sur chaque variante : il veut un message lisible et une chaîne de causes.
`anyhow::Result<T>` est un alias pour `Result<T, anyhow::Error>`, un type
d'erreur dynamique qui accepte n'importe quelle erreur implémentant
`std::error::Error + Send + Sync`.

- `?` convertit automatiquement toute erreur standard en `anyhow::Error` ;
- `.context("ce que je faisais")` (ou `.with_context(|| ...)`) ajoute une
  couche d'explication ;
- `format!("{err:#}")` affiche **toutes** les causes (`cause: source`),
  contrairement à `{err}` qui n'affiche que le contexte le plus externe.

Règle pragmatique : **`thiserror` dans les libs, `anyhow` dans les binaires**.

## 5. `panic!`, `unwrap`, `expect`

`panic!` correspond à une violation d'invariant : le programme s'arrête (ou
déroule la pile selon `panic = "unwind"`), comme une exception non attrapée
en Java/Python, ou un `panic` Go — mais Rust ne prévoit pas de `recover`
idiomatique pour la logique métier.

| Appel | Quand l'utiliser |
|---|---|
| `unwrap()` | prototyping, tests, ou invariant **prouvé** (ex. `1..=n` non vide) |
| `expect("raison")` | idem, avec un message qui documente l'invariant violé |
| `panic!` | bug de programme, état impossible |
| `Result` / `?` | toute erreur attendue : entrée utilisateur, fichier, réseau, parsing |

> En production, un `unwrap()` sur une entrée externe est un crash potentiel ;
> les tests du cours vérifient les cas d'erreur, donc `unwrap()` y échouera.

## 6. Pièges classiques

1. **`ok_or` avec une allocation systématique** : préférer `ok_or_else(|| format!(...))` quand le message construit une `String`.
2. **Utiliser `{err}` au lieu de `{err:#}` avec `anyhow`** : le premier cache la cause profonde.
3. **Mettre `#[from]` sur deux variantes du même type** : `From` devient ambigu ; utiliser `#[source]` pour l'une d'elles.
4. **Oublier `#[derive(Debug)]` sur le type d'erreur** : `Result::unwrap`/`expect` et `?` vers `Box<dyn Error>` en ont besoin.
5. **Comparer des `f64` avec `==` pour détecter `0.0`** : ici c'est voulu (`-0.0 == 0.0` est `true`), mais éviter `==` pour comparer deux résultats de calcul flottant.
6. **Confondre `Error` et `Display`** : `thiserror` génère les deux ; avec une implémentation manuelle, les deux sont nécessaires pour satisfaire `std::error::Error`.

## 7. Exercices

Dépendances : `thiserror = "2"` et `anyhow = "1"`. Remplacez chaque `todo!()`
de `src/lib.rs` par une implémentation conforme au contrat.

### Exercice 1 — `ParseError` et `ConfigError`

Les deux enums sont déjà déclarés avec `#[derive(Debug, PartialEq, Eq, thiserror::Error)]`
et les attributs `#[error(...)]` / `#[error(transparent)]` / `#[from]` :
`ParseError::{Empty, InvalidNumber(String), OutOfRange(i64)}` et
`ConfigError::{MalformedLine(String), Parse(ParseError)}`.

### Exercice 2 — `parse_positive_port`

```rust
pub fn parse_positive_port(s: &str) -> Result<u16, ParseError>
```

- `s.trim().is_empty()` -> `Err(ParseError::Empty)` ;
- `s.trim()` n'est pas un entier `i64` valide ->
  `Err(ParseError::InvalidNumber(s.to_string()))` (la chaîne **d'origine**, non rognée) ;
- entier `< 1` ou `> 65535` -> `Err(ParseError::OutOfRange(n))` ;
- sinon `Ok(n as u16)`.

### Exercice 3 — `divide`

```rust
pub fn divide(a: f64, b: f64) -> Result<f64, String>
```

`b == 0.0` -> `Err(String::from("division par zero"))`, sinon `Ok(a / b)`.

### Exercice 4 — `first_or_err`

```rust
pub fn first_or_err<T>(opt: Option<T>, msg: &'static str) -> Result<T, &'static str>
```

`Some(v)` -> `Ok(v)`, `None` -> `Err(msg)`.

### Exercice 5 — `read_config`

```rust
pub fn read_config(input: &str) -> Result<(String, u16), ConfigError>
```

- Chaque ligne est rognée (`trim`) ; lignes vides et lignes commençant par `#`
  ignorées.
- Séparation au premier `=` ; une ligne sans `=`, ou dont la clé n'est ni
  `host` ni `port`, -> `Err(ConfigError::MalformedLine(ligne_rognée))`.
- La valeur de `port` passe par `parse_positive_port` et l'erreur est
  convertie en `ConfigError::Parse` via `?`.
- `host` manquant -> `MalformedLine("host manquant")` ;
  `port` manquant -> `MalformedLine("port manquant")`.
- Clés dupliquées : la dernière occurrence l'emporte.
- Succès -> `Ok((host, port))`.

### Exercice 6 — `read_config_anyhow`

```rust
pub fn read_config_anyhow(input: &str) -> anyhow::Result<(String, u16)>
```

Même logique que `read_config`, avec `?` et `anyhow::Context` pour ajouter le
contexte `"configuration invalide"`. En cas d'erreur,
`format!("{err:#}")` doit contenir ce contexte **et** la cause profonde
(`"ligne mal formee"`, `"champ vide"`, `"nombre invalide"` ou `"hors bornes"`).

## 8. Vérification

Depuis `chapitre-11-gestion-des-erreurs` :

```powershell
.\verify.ps1
```
