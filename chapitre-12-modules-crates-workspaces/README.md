# Chapitre 12 — Modules, crates, workspaces & visibilité

Un projet Rust qui grandit ne tient pas dans un seul fichier. Ce chapitre
explique comment organiser le code en **modules**, ce que signifient les
différents niveaux de **visibilité**, comment Cargo compose les **crates** et
les **workspaces**, et comment générer et tester la documentation.

## 1. Crate, package, module

- **Crate** : unité de compilation en Rust. Une crate est soit une
  **bibliothèque** (`src/lib.rs`), soit un **binaire** (`src/main.rs`).
- **Package** : unité Cargo (`Cargo.toml`), qui peut contenir une bibliothèque
  et/ou plusieurs binaires (`src/bin/*.rs`).
- **Module** : espace de noms à l'intérieur d'une crate, déclaré par `mod`.

Un fichier `src/lib.rs` est la racine de la crate bibliothèque : son nom est
celui du champ `name` de `Cargo.toml` (avec `_` au lieu de `-`), et c'est ce
nom que les tests d'intégration et les autres crates utilisent pour importer.

## 2. `mod`, `pub`, et les niveaux de visibilité

Par défaut, **tout est privé** au module où il est défini : contrairement à Go
(où un identifiant commençant par une majuscule est exporté) ou à Python
(visibilité par convention `_`), en Rust la visibilité est explicite.

| Modificateur | Portée |
|---|---|
| (aucun) | module courant et ses descendants |
| `pub` | visible partout (y compris hors de la crate) |
| `pub(crate)` | visible dans toute la crate, pas hors de la crate |
| `pub(super)` | visible dans le module parent (et ses descendants) |
| `pub(in chemin::vers::ancêtre)` | visible dans un ancêtre précis |

Un module **privé** peut parfaitement contenir des items `pub` : ils ne sont
alors accessibles que via le chemin de leur module parent. Les tests unitaires
dans `#[cfg(test)] mod tests` profitent de cette règle : ils peuvent tester
des fonctions privées du module qui les contient.

## 3. Chemins absolus, relatifs, `use`, `super`, `crate`

```rust
mod config;                     // charge src/config.rs
pub mod math;                   // charge src/math.rs, visible dehors

use crate::config::Config;      // chemin absolu depuis la racine de la crate
use self::math::mean;           // chemin relatif au module courant
use super::config::Config;      // depuis un module enfant vers le parent
```

- `crate::...` part toujours de `src/lib.rs` (ou `src/main.rs`) ;
- `self::...` part du module courant ;
- `super::...` part du module parent (comme `..` dans un chemin de fichiers) ;
- `use` crée un alias dans l'espace de noms courant, sans déplacer le code ;
- `use std::collections::{HashMap, HashSet};` regroupe plusieurs imports.

Analogies : `package`/`import` en Java/Kotlin, `package`/`import` en Go,
`namespace`/`using` en C++, `module`/`from ... import` en Python,
`require`/`import` en JS.

## 4. `pub use` : réexporter une API stable

`pub use config::Config;` rend `Config` accessible directement à la racine
(`chapitre_12_...::Config`) tout en gardant son implémentation dans
`src/config.rs`. C'est un outil d'**encapsulation de l'API publique** : on peut
réorganiser les fichiers internes sans casser les appelants.

C'est aussi ainsi que les préludes exposent leurs types : `std::prelude`
réexporte `Vec`, `Option`, `Result`, etc.

> `pub use` ne duplique pas le type : il crée un second chemin vers la même
> définition. `Config` et `config::Config` sont exactement le même type.

## 5. Séparation `src/lib.rs` + fichiers de modules

Pour un module `foo` déclaré dans `src/lib.rs`, Cargo cherche :

1. `src/foo.rs` (forme préférée pour un module simple) ;
2. `src/foo/mod.rs` (forme classique, utile si `foo` a ses propres sous-modules) ;
3. `src/foo.rs` + `src/foo/*.rs` pour les sous-modules (style 2018/2021).

Dans ce chapitre, la structure est imposée :

```text
src/lib.rs      -> pub mod config; pub mod math; pub use config::Config; compute
src/config.rs   -> struct Config + parse
src/math.rs     -> mean, gcd, median
```

Les tests d'intégration dans `tests/` ne voient que l'API **publique** de la
crate : c'est une excellente vérification de la façade exposée.

## 6. `Cargo.toml` : features, dev-dependencies, workspace

```toml
[package]
name = "mon_projet"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1"

[dev-dependencies]
tempfile = "3"          # uniquement pour cargo test, jamais dans le binaire

[features]
default = []
json = ["serde"]        # active une dépendance optionnelle

[dependencies.serde]
version = "1"
optional = true
```

- `[dependencies]` : compilation normale ;
- `[dev-dependencies]` : disponible dans `tests/`, `examples/`, benches et
  doctests, **pas** dans la librairie publiée ;
- `[features]` : compilation conditionnelle (`#[cfg(feature = "json")]`) ;
- `[workspace]` : déclare la racine d'un espace de travail ; ici il est vide
  pour isoler ce chapitre des autres dossiers du cours.

### Exemple commenté de workspace Cargo

Un workspace regroupe plusieurs crates qui partagent un `Cargo.lock` et un
dossier `target/` commun. Voici un exemple **illustratif** (distinct des
exercices) :

```text
mon-workspace/
├── Cargo.toml            # [workspace] members = ["core", "cli"]
├── core/
│   ├── Cargo.toml        # name = "mon_core" (bibliothèque)
│   └── src/lib.rs
└── cli/
    ├── Cargo.toml        # name = "mon_cli" (binaire, dépend de mon_core)
    └── src/main.rs
```

```toml
# mon-workspace/Cargo.toml
[workspace]
resolver = "2"
members = ["core", "cli"]
```

```toml
# cli/Cargo.toml
[package]
name = "mon_cli"
version = "0.1.0"
edition = "2021"

[dependencies]
mon_core = { path = "../core" }
```

Depuis la racine du workspace : `cargo build --workspace` compile toutes les
crates, `cargo test -p mon_core` ne teste que `core`, et
`cargo run -p mon_cli` lance le binaire. C'est l'équivalent d'un projet
multi-modules Gradle/Maven ou d'un monorepo Go à plusieurs `go.mod` reliés par
`replace`, mais avec une résolution de dépendances unifiée.

## 7. `cargo doc --open` et doctests

```powershell
cargo doc --no-deps --open
```

Les commentaires de documentation `///` deviennent de la documentation HTML
(rustdoc), avec les liens vers les types et les exemples exécutables :

```rust
/// Retourne le double de `x`.
///
/// # Exemples
///
/// ```
/// assert_eq!(2, 2);
/// ```
pub fn exemple(x: i32) -> i32 { todo!() }
```

`cargo test` exécute aussi les blocs ```` ``` ```` des doc-comments : ce sont
les **doctests**. Ils garantissent que la documentation reste synchronisée avec
le code.

Conventions de nommage : `snake_case` pour fonctions, variables, modules et
champs ; `CamelCase` pour types (structs, enums, traits) ; `SCREAMING_SNAKE_CASE`
pour constantes ; `_` pour une valeur volontairement ignorée. `cargo clippy`
signale les écarts.

## 8. Pièges classiques

1. **Oublier `pub mod`** dans `src/lib.rs` : le fichier `src/config.rs` existe
   mais n'est jamais compilé ni accessible.
2. **Confondre `pub` sur un module et `pub` sur ses items** : `mod config;`
   privé + `pub struct Config` ne rend pas `config::Config` accessible dehors
   (sauf réexport `pub use`).
3. **Utiliser `super::` depuis la racine** : `super` n'existe pas dans
   `src/lib.rs`, utiliser `crate::`.
4. **Nommer un module comme sa crate** : `use chapitre_12_...::config;` peut
   entrer en conflit avec une variable locale ; préférer des alias explicites.
5. **Mettre des dépendances de test dans `[dependencies]`** : elles gonflent
   la bibliothèque ; utiliser `[dev-dependencies]`.
6. **Tester un détail privé dans `tests/`** : les tests d'intégration ne voient
   que `pub` ; placer les tests d'internes dans `#[cfg(test)]` du module.
7. **Écrire `mod.rs` et `foo.rs` en même temps** pour le même module : erreur
   `E0761` ; choisir une seule convention.

## 9. Exercices

Std uniquement. Complétez les trois fichiers `src/config.rs`, `src/math.rs` et
`src/lib.rs` en remplaçant chaque `todo!()`.

### Exercice 1 — `src/config.rs` : `Config` et `parse`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub verbose: bool,
}

pub fn parse(input: &str) -> Result<Config, String>
```

- Chaque ligne est rognée (`trim`) ; lignes vides et lignes commençant par `#`
  ignorées.
- Séparation au premier `=` ; clé et valeur rognées.
- Clés reconnues : `host` (chaîne), `port` (entier `u16`), `verbose`
  (exactement `"true"` ou `"false"`, sensible à la casse).
- Clé inconnue, ligne sans `=`, valeur invalide -> `Err(String)` (message libre).
- Clés absentes -> `host = "localhost"`, `port = 8080`, `verbose = false`.
- Clés dupliquées : la dernière occurrence l'emporte.

### Exercice 2 — `src/math.rs` : `mean`

```rust
pub fn mean(values: &[f64]) -> Option<f64>
```

`None` si vide, sinon `Some(somme / longueur)`.

### Exercice 3 — `src/math.rs` : `gcd`

```rust
pub fn gcd(mut a: u64, mut b: u64) -> u64
```

Plus grand diviseur commun (algorithme d'Euclide) ; `gcd(0, 0) == 0`.

### Exercice 4 — `src/math.rs` : `median`

```rust
pub fn median(values: &[f64]) -> Option<f64>
```

`None` si vide ; nombre impair -> valeur centrale ; nombre pair -> moyenne des
deux valeurs centrales. Les entrées sont triées par ordre croissant (trier une
copie est aussi acceptable).

### Exercice 5 — `src/lib.rs` : modules et `compute`

```rust
pub mod config;
pub mod math;
pub use config::Config;

pub fn compute(cfg: &Config, data: &[f64]) -> Option<f64>
```

`compute` retourne exactement `math::mean(data)` : `cfg.verbose` n'impacte pas
le résultat et la fonction ne produit aucun affichage (`eprintln!` interdit).

## 10. Vérification

Depuis `chapitre-12-modules-crates-workspaces` :

```powershell
.\verify.ps1
```
