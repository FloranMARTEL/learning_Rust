# Chapitre 3 — Bilan Partie 0

Ce chapitre consolide les chapitres 1 et 2. Vous y trouverez un tableau
récapitulatif, une checklist d'auto-évaluation, un quiz **sans corrigé** et un
mini-projet de consolidation qui réutilise toutes les notions vues jusqu'ici.

## 1. Synthèse de la Partie 0

| Notion | Chapitre | À retenir |
|---|---|---|
| `rustup` / `rustc` / `cargo` | 1 | `rustup` gère les toolchains, `cargo` pilote `rustc` et les dépendances |
| `cargo check` / `build` / `run` / `test` | 1 | `check` analyse vite, `test --no-run` vérifie la compilation des tests |
| `cargo fmt` / `cargo clippy` | 1 | formatage déterministe + linter strict (`-D warnings`) |
| `Cargo.toml` / `Cargo.lock` | 1 | manifeste (`edition = "2021"`) / versions figées ; std sans dépendance |
| crates.io & semver | 1 | `MAJOR.MINOR.PATCH`, `"1.4.2"` = `>=1.4.2, <2.0.0` |
| Écosystème | 1 | Tokio (async), Axum / Actix-web (HTTP), SQLx + SQLite (SQL) |
| `&str` vs `String` | 1 | vue UTF-8 empruntée vs tampon possédé |
| `s.len()` vs caractères | 1 | `len()` compte des **octets** ; `"é"` = 2 octets mais 1 caractère |
| Lignes & mots | 1 | `\n` / `\r\n`, pas de ligne fantôme après séparateur final ; whitespace Unicode |
| `let` / `let mut` | 2 | immuable par défaut ; `mut` autorise la réassignation |
| Shadowing | 2 | redéclarer `let` change la liaison et peut changer de type |
| Inférence | 2 | `i32` et `f64` par défaut ; annotations quand le contexte manque |
| Scalaires | 2 | `i8..i128`, `u8..u128`, `isize/usize`, `f32/f64`, `bool`, `char` (4 o) |
| `[T; N]` vs `&[T]` | 2 | tableau de taille fixe vs slice (pointeur + longueur) |
| `const` vs `static` | 2 | valeur dupliquée vs instance unique à adresse fixe |
| `as` vs `try_from` | 2 | `as` tronque silencieusement ; `try_from` renvoie `Result` |
| Débordement | 2 | panique en debug, wrapping en release ; utiliser `checked_*` |
| `todo!()` | 1-3 | compile (type `!`) mais panique à l'exécution |

## 2. Checklist d'auto-évaluation

Cochez chaque point que vous savez expliquer **sans regarder le cours** :

- [ ] Je sais installer Rust avec rustup et vérifier `rustc --version` / `cargo --version`.
- [ ] Je sais créer un projet bibliothèque et distinguer `src/lib.rs`, `Cargo.toml`, `Cargo.lock` et `tests/`.
- [ ] Je sais expliquer le rôle de `cargo check`, `cargo test --no-run`, `cargo fmt` et `cargo clippy -- -D warnings`.
- [ ] Je sais à quoi servent Tokio, Axum / Actix-web, SQLx et SQLite dans la stack finale.
- [ ] Je sais pourquoi `s.len()` ne compte pas les caractères Unicode et comment compter ces derniers.
- [ ] Je sais gérer `\r\n`, le newline final et les whitespace Unicode.
- [ ] Je sais expliquer la différence entre `let mut` et le shadowing.
- [ ] Je connais les types entiers signés/non signés, `usize`, `f64`, `bool` et `char`.
- [ ] Je sais distinguer un tableau `[T; N]`, une slice `&[T]` et une chaîne `&str`.
- [ ] Je sais pourquoi `as` est dangereux et quand utiliser `try_from` ou `checked_add` / `checked_mul`.
- [ ] Je sais ce qui change en cas de débordement entre debug et release.
- [ ] Je comprends pourquoi `todo!()` compile mais fait échouer `cargo test`.

## 3. Quiz (6 questions, sans corrigé)

Répondez mentalement ou sur papier, puis confrontez vos réponses à vos
implémentations et aux tests. Aucun corrigé n'est fourni.

1. Pourquoi `cargo test --no-run` réussit-il sur un `src/lib.rs` rempli de
   `todo!()`, alors que `cargo test` échoue ?
2. Quelle est la valeur de `"🦀".len()` et pourquoi diffère-t-elle du nombre de
   caractères Unicode ? Quelle est la valeur de `"a\n".lines().count()` ?
3. Après `let x = "10"; let x = x.parse::<u8>().unwrap();`, quelle est la
   différence avec `let mut x = "10"; x = "11";` ? Lequel des deux est autorisé ?
4. Pourquoi `255u16 as u8` ne déclenche-t-il aucune erreur, et quelle API
   standard permet de détecter une telle perte ?
5. Quelle différence de comportement existe entre `200u8 + 100u8` en mode debug
   et en mode release ? Comment écrire une addition qui ne dépend pas du profil ?
6. En quoi `const MAX: u32 = 10;` diffère-t-il de `static MAX: u32 = 10;` ?

## 4. Mini-projet de consolidation — « Analyseur de rapports »

Vous allez réunir les notions des chapitres 1 et 2 dans un unique module
`src/lib.rs`. Toutes les fonctions et la structure sont **publiques**, afin que
les tests d'intégration puissent les appeler depuis `tests/`.

### 4.1 Structure `Report`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
    pub longest_line: usize,
}
```

Les derives `Debug`, `Clone` et `PartialEq` permettent respectivement
l'affichage de débogage, la copie et la comparaison dans les tests.

### 4.2 Exercice 1 — `analyze`

```rust
pub fn analyze(text: &str) -> Report
```

Calcule les quatre métriques :

- `lines` : nombre de lignes (`0` pour `""` ; séparateurs `\n` / `\r\n` ;
  séparateur final sans ligne supplémentaire) ;
- `words` : mots séparés par whitespace Unicode ;
- `chars` : caractères Unicode (pas d'octets) ;
- `longest_line` : longueur **en caractères Unicode** de la plus longue ligne,
  séparateurs de ligne exclus ; `0` si le texte est vide ou ne contient que des
  séparateurs.

Exemple : `analyze("a\nbbbbb\nc")` donne
`Report { lines: 3, words: 3, chars: 9, longest_line: 5 }`.

### 4.3 Exercice 2 — `Report::format`

```rust
impl Report {
    pub fn format(&self) -> String
}
```

Retourne exactement :
`"lignes={lines} mots={words} chars={chars} max={longest_line}"`.

Exemple : le rapport ci-dessus donne
`"lignes=3 mots=3 chars=9 max=5"`.

### 4.4 Exercice 3 — `stats`

```rust
pub fn stats(values: &[f64]) -> Option<(f64, f64)>
```

Retourne `(min, max)` parmi les valeurs **finies** (`is_finite`), ou `None` si
la slice est vide ou ne contient que `NaN` / `+inf` / `-inf`.
Exemple : `stats(&[3.0, f64::NAN, 1.0]) == Some((1.0, 3.0))`.

### 4.5 Exercice 4 — `temperature_report`

```rust
pub fn temperature_report(celsius: &[f64]) -> Option<String>
```

Applique la conversion Celsius → Fahrenheit (`c * 9.0 / 5.0 + 32.0`) à chaque
valeur finie, puis retourne `"min={min_f} max={max_f}"` avec **une décimale**
(`{:.1}`), ou `None` s'il n'y a aucune valeur finie.
Exemple : `temperature_report(&[0.0, 100.0])` donne
`Some("min=32.0 max=212.0".to_string())`.

### 4.6 Cas limites à couvrir

- chaîne vide, uniquement `\n` ou `\r\n`, newline final, tabulations ;
- accents précomposés vs décomposés, emoji ;
- slice vide, tout `NaN`, tout infini, mélange fini / non fini ;
- une seule valeur finie (min = max) ;
- températures négatives et décimales (formatage à une décimale).

## 5. Vérification

Depuis `chapitre-03-bilan-partie-0` :

```powershell
.\verify.ps1
```

Une fois les **trois chapitres** terminés, validez toute la Partie 0 depuis la
racine du cours :

```powershell
.\scripts\verify-partie-0.ps1
```

Ce script exécute `verify.ps1` de chaque chapitre et affiche
`PARTIE 0 VALIDEE` si tout passe sans erreur ni warning.
