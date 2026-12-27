# Chapitre 14 — Bilan Partie 2

Ce chapitre consolide les chapitres 10 à 13 : **traits & génériques**,
**gestion des erreurs**, **modules & workspaces**, **tests / formatage /
clippy**. Vous trouverez une synthèse, une checklist, un **quiz de 6 questions
sans corrigé** et un mini-projet « bibliothèque de rapports » réparti sur
plusieurs modules.

## 1. Synthèse de la Partie 2

| Notion | Chapitre | À retenir |
|---|---|---|
| `trait` / `impl Trait for T` | 10 | contrat nominal explicite ; méthodes par défaut possibles |
| `#[derive(...)]` | 10 | `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` |
| `Display` vs `Debug` | 10 | `{}` vs `{:?}` ; `Display` s'implémente à la main |
| `From` / `Into`, `Deref`, `Drop` | 10 | conversions, coercion d'emprunt, RAII à la sortie de portée |
| Génériques & bornes | 10 | `T: Trait`, `where` ; monomorphisation = zéro coût à l'exécution |
| `dyn Trait` / vtable | 10 | dispatch dynamique, *fat pointer*, permet l'hétérogénéité |
| `impl Trait` | 10 | en argument = générique ; en retour = un seul type concret caché |
| `Result<T, E>` / `?` | 11 | erreurs récupérables dans le type ; `?` convertit via `From` |
| `Option` -> `Result` | 11 | `ok_or`, `ok_or_else`, `map_err` |
| `thiserror` | 11 | enums d'erreurs typées pour les bibliothèques (`#[error]`, `#[from]`) |
| `anyhow` | 11 | erreur dynamique + contexte pour les binaires (`format!("{err:#}")`) |
| `panic!` / `unwrap` | 11 | invariants violés, tests — jamais pour une entrée externe |
| `mod` / `pub` | 12 | tout est privé par défaut ; `pub(crate)`, `pub(super)`, `pub use` |
| Chemins | 12 | `crate::`, `self::`, `super::` ; `src/lib.rs` = racine |
| `Cargo.toml` | 12 | `[dependencies]`, `[dev-dependencies]`, `[features]`, `[workspace]` |
| `cargo doc` / doctests | 12 | `///` génère la doc et des exemples exécutés par `cargo test` |
| `#[cfg(test)]` / `tests/` | 13 | tests unitaires (privés autorisés) vs intégration (API publique seule) |
| `cargo test` | 13 | filtres, `-- --nocapture`, `--test-threads`, `--no-run` |
| `cargo fmt --check` | 13 | style canonique, vérifié avant tout |
| `cargo clippy -- -D warnings` | 13 | lints statiques, 0 warning toléré |

### Le fil rouge de la Partie 2

1. **Abstraire sans payer** : un `trait` + un générique donnent la même
   performance que du code spécialisé à la main (monomorphisation) ; on ne
   paie une vtable que si l'on choisit `dyn Trait`.
2. **Rendre les erreurs explicites** : un type d'erreur fini et typé dans une
   librairie, `anyhow` + contexte dans un binaire, `?` pour propager.
3. **Structurer la visibilité** : privé par défaut, `pub` uniquement sur la
   façade voulue, `pub use` pour stabiliser l'API.
4. **Prouver par les tests** : spécification exécutable, formatage canonique et
   zéro warning sont les trois garde-fous automatiques.

## 2. Checklist d'auto-évaluation

Cochez chaque point que vous savez expliquer **sans regarder le cours** :

- [ ] Je sais implémenter un trait pour un type et dériver `Debug`, `Clone`, `PartialEq`.
- [ ] Je sais expliquer la différence entre `Display` et `Debug`, `Eq` et `PartialEq`, `Ord` et `PartialOrd`.
- [ ] Je sais écrire une borne `T: Trait + Copy` et une clause `where`.
- [ ] Je sais expliquer la monomorphisation et ce qu'est une vtable.
- [ ] Je sais quand utiliser `impl Trait`, `T: Trait` ou `dyn Trait`.
- [ ] Je sais propager une erreur avec `?` et la convertir avec `From`/`#[from]`.
- [ ] Je sais transformer un `Option` en `Result` avec `ok_or_else` et adapter une erreur avec `map_err`.
- [ ] Je sais pourquoi `thiserror` convient à une lib et `anyhow` à un binaire.
- [ ] Je sais lire `format!("{err:#}")` pour voir toute la chaîne de causes.
- [ ] Je sais quand `unwrap()` est acceptable et quand il faut absolument l'éviter.
- [ ] Je sais expliquer `pub`, `pub(crate)`, `pub(super)` et `pub use`.
- [ ] Je sais organiser `src/lib.rs`, `src/*.rs` et écrire un `[workspace]` Cargo.
- [ ] Je sais la différence entre `#[cfg(test)]` et `tests/*.rs`.
- [ ] Je sais filtrer les tests, afficher la sortie et exécuter les doctests.
- [ ] Je sais pourquoi `cargo fmt --check` et `cargo clippy -- -D warnings` sont obligatoires.

## 3. Quiz (6 questions, sans corrigé)

Répondez mentalement ou sur papier, puis confrontez vos réponses à vos
implémentations et aux tests. **Aucun corrigé n'est fourni.**

1. Pourquoi `fn f(items: &[T]) where T: Summary` génère-t-il du code
   spécialisé par type, alors que `fn f(items: &[&dyn Summary])` utilise une
   vtable ? Quel est le compromis en taille du binaire et en vitesse ?
2. Pourquoi `impl Summary for Article` doit-il être écrit explicitement en
   Rust alors qu'en Go il suffit que `Article` possède la méthode `Summary` ?
   Quel problème cela résout-il entre crates indépendantes ?
3. Que fait exactement `?` sur `Err(e)` dans une fonction retournant
   `Result<_, ConfigError>` ? Quelle relation entre `ParseError` et
   `ConfigError` rend `parse_positive_port(...)?` légal ?
4. En quoi `anyhow::Error` et un enum `thiserror` diffèrent-ils quant aux
   appelants possibles ? Pourquoi `{err:#}` affiche plus d'informations que
   `{err}` ?
5. Un fichier `src/config.rs` existe mais `tests/exercises.rs` ne peut pas
   accéder à `config::parse` : quelles sont les deux causes possibles et
   comment les corriger sans déplacer le fichier ?
6. Pourquoi un test qui appelle `todo!()` échoue-t-il même sans
   `#[should_panic]` ? Pourquoi `#[should_panic]` sans `expected` est-il
   dangereux dans un exercice ?

## 4. Mini-projet — « Bibliothèque de rapports »

Vous allez réunir les notions de la Partie 2 dans une crate multi-modules.
Les trois fichiers sont imposés : `src/error.rs`, `src/report.rs`,
`src/lib.rs`. Std uniquement, aucune dépendance externe.

### 4.1 `src/error.rs`

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ReportError {
    Empty,
    InvalidValue(String),
    Overflow,
}
```

Implémenter `std::fmt::Display for ReportError` :

- `Empty` -> `"champ vide"` ;
- `InvalidValue(v)` -> `"valeur invalide : {v}"` ;
- `Overflow` -> `"trop de metriques"`.

### 4.2 `src/report.rs`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    pub name: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub title: String,
    pub metrics: Vec<Metric>,
}
```

Méthodes de `impl Report` :

- `pub fn new(title: &str) -> Result<Report, ReportError>` :
  `title.trim().is_empty()` -> `Err(ReportError::Empty)`, sinon
  `Report { title: title.to_string(), metrics: Vec::new() }`.
- `pub fn add_metric(&mut self, name: &str, value: f64) -> Result<(), ReportError>`
  : vérifications **dans cet ordre** :
  1. `name.trim().is_empty()` -> `Err(ReportError::Empty)` ;
  2. `!value.is_finite()` -> `Err(ReportError::InvalidValue(value.to_string()))`
     (`"NaN"`, `"inf"`, `"-inf"`) ;
  3. `self.metrics.len() >= 1000` -> `Err(ReportError::Overflow)` ;
  4. sinon ajouter `Metric { name: name.to_string(), value }` et `Ok(())`.
- `pub fn average(&self) -> Option<f64>` :
  `None` si aucune métrique, sinon `Some(somme / nombre)`.
- `pub fn render(&self) -> String` :
  - aucune métrique -> exactement `"# {title}\nmoyenne=NA"` ;
  - sinon `"# {title}\n"`, puis pour chaque métrique
    `"{name}={value:.2}\n"`, puis `"moyenne={avg:.2}"` (sans `\n` final).

### 4.3 `src/lib.rs`

```rust
pub mod error;
pub mod report;

pub use error::ReportError;
pub use report::{Metric, Report};

pub fn parse_metrics(input: &str) -> Result<Report, ReportError>
```

Contrat de `parse_metrics` :

- la première ligne est le titre, passée à `Report::new` ; `""` ->
  `Err(ReportError::Empty)` ;
- chaque ligne suivante est rognée (`trim`) ; les lignes vides sont ignorées ;
- séparation au premier `=` ; clé et valeur rognées ;
- ligne sans `=` ou clé vide -> `Err(ReportError::InvalidValue(ligne_rognée))` ;
- valeur non convertible en `f64` -> `Err(ReportError::InvalidValue(valeur))` ;
- ajout via `report.add_metric(cle, valeur)?` : les erreurs de validation
  (`Empty`, `InvalidValue` pour les valeurs non finies, `Overflow`) sont
  propagées telles quelles ;
- succès -> `Ok(report)`.

### 4.4 Cas limites couverts par les tests

- titres et noms vides ou blancs, `NaN` / `inf` / `-inf`, 1000 vs 1001 métriques ;
- ordre de priorité des validations dans `add_metric` ;
- rendu avec 0, 1 ou plusieurs métriques, arrondi `{:.2}`, absence de `\n` final ;
- lignes vides, espaces autour de `=` et des valeurs, valeur non numérique,
  ligne sans `=`, propagation de `Overflow` depuis `parse_metrics`.

## 5. Vérification

Depuis `chapitre-14-bilan-partie-2` :

```powershell
.\verify.ps1
```

Une fois les **cinq chapitres** terminés, validez toute la Partie 2 depuis la
racine du cours :

```powershell
.\scripts\verify-partie-2.ps1
```

Ce script exécute `verify.ps1` de chaque chapitre et affiche
`PARTIE 2 VALIDEE` si tout passe sans erreur ni warning.
