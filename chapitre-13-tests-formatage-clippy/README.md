# Chapitre 13 — Tests, formatage & clippy

Écrire du code qui compile n'est que la première étape. Ce chapitre couvre
les outils qui font la qualité d'un projet Rust : **tests automatisés** à
plusieurs niveaux, **formatage canonique** et **lints statiques**.

## 1. Tests unitaires : `#[cfg(test)]` et `#[test]`

On place les tests unitaires dans un module `mod tests` annoté
`#[cfg(test)]` (compilé uniquement par `cargo test`, pas par `cargo build`) :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemple() {
        assert_eq!(2 + 2, 4);
    }
}
```

`use super::*;` donne accès aux items du module parent, **y compris privés** :
c'est la grande différence avec les tests d'intégration. Un test est une
fonction sans paramètre qui réussit si elle ne panique pas.

| Macro | Rôle |
|---|---|
| `assert!(cond)` | échoue si `cond` est faux |
| `assert_eq!(a, b)` | exige `a == b` (`PartialEq + Debug`), affiche les deux valeurs |
| `assert_ne!(a, b)` | exige `a != b` |
| `assert!(cond, "message : {x}")` | message personnalisé en cas d'échec |
| `#[should_panic(expected = "texte")]` | réussit **uniquement** si le test panique avec ce texte |

> Un `todo!()` panique avec `"not yet implemented"` : ne jamais utiliser
> `#[should_panic]` pour « faire passer » un exercice non terminé.

## 2. Tests d'intégration dans `tests/`

Chaque fichier `tests/*.rs` est compilé comme une **crate séparée** qui
importe votre bibliothèque comme un client externe :

```rust
use chapitre_13_tests_formatage_clippy::normalize;

#[test]
fn exemple() {
    assert_eq!(normalize("  A  "), "a");
}
```

Conséquence importante : seuls les items `pub` sont visibles. C'est le
meilleur endroit pour vérifier la **façade publique** et les combinaisons de
fonctions. Les tests visibles de ce cours sont des tests d'intégration ; les
tests cachés sont injectés temporairement dans `tests/_hidden_extra.rs`.

## 3. Commandes `cargo test`

```powershell
cargo test                          # lib unitaires + tests/ + doctests
cargo test normalize                # filtre : ne lance que les tests dont le nom contient "normalize"
cargo test --test exercises         # un seul fichier de tests d'intégration
cargo test -- --nocapture           # afficher stdout/stderr des tests (par défaut capturés)
cargo test -- --test-threads=1      # exécution séquentielle
cargo test -- --ignored             # lancer les tests marqués #[ignore]
cargo test --no-run                 # compiler sans exécuter
```

Par défaut, les tests s'exécutent **en parallèle** sur plusieurs threads :
ils ne doivent donc pas partager d'état global mutable ni dépendre de l'ordre.
Le filtre et `-- --nocapture` sont séparés par `--` : ce qui suit appartient au
binaire de test, pas à Cargo.

## 4. Doctests

Les exemples dans les commentaires `///` sont compilés et exécutés par
`cargo test` :

```rust
/// Double un entier.
///
/// ```
/// assert_eq!(6, 3 * 2);
/// ```
pub fn exemple(x: i32) -> i32 { todo!() }
```

Un doctest qui échoue signale une documentation obsolète. Pour un bloc qui ne
doit pas être exécuté (pseudo-code), utiliser ``` ```ignore ``` ou
``` ```text ```.

## 5. `cargo fmt` : formatage canonique

`rustfmt` impose un style unique (indentation de 4 espaces, retours à la
ligne, espacement des opérateurs) : plus de débats sur le style entre
développeurs, comme `gofmt` en Go ou `black` en Python.

```powershell
cargo fmt              # formate tout le package
cargo fmt --check      # vérifie sans modifier (utilisé par verify.ps1)
```

Un `verify.ps1` commence toujours par `cargo fmt --check` : un fichier non
formaté fait échouer la vérification même si la logique est correcte.

## 6. `cargo clippy` et `-D warnings`

`clippy` est le linter officiel : il détecte les idiomatismes manqués, les
pièges d'ownership, les comparaisons flottantes discutables, les boucles
qui peuvent devenir des itérateurs, etc.

```powershell
cargo clippy --all-targets -- -D warnings
```

- `--all-targets` : analyse `src/`, `tests/`, `examples/`, `benches/` ;
- `-D warnings` : **transforme chaque warning en erreur** (équivalent de
  `-Werror` en C/C++ ou `treatWarningsAsErrors` en .NET).

C'est ce qui garantit zéro avertissement dans le code livré. Lire le message
de clippy est souvent l'occasion d'apprendre une API plus idiomatique
(`iter().map(...)` au lieu d'un `for` avec `push`, `is_none_or`, etc.).

## 7. TDD léger

Cycle court et itératif :

1. **Rouge** : lire le contrat et les tests, constater qu'ils échouent (`todo!()`) ;
2. **Vert** : implémenter le plus simplement pour satisfaire les tests ;
3. **Refactor** : `cargo fmt`, `cargo clippy`, ajouter des cas limites.

Ici les tests servent de **spécification exécutable** : ils décrivent
exactement les entrées, sorties et cas limites attendus.

## 8. Pièges classiques

1. **Oublier `#[cfg(test)]`** : le module de tests est compilé en production et
   ses `use super::*` / macros polluent la crate.
2. **Tester un comportement dépendant de l'ordre de `HashMap`** : trier avant
   de comparer (cf. chapitre 8).
3. **`#[should_panic]` trop large** : sans `expected = "..."`, un `todo!()` ou
   une erreur sans rapport passe le test ; toujours préciser le message.
4. **Ignorer les warnings clippy** : avec `-D warnings`, un seul `unused_variables`
   ou `needless_return` bloque toute la vérification.
5. **Oublier `--all-targets`** : les lints dans `tests/` ne seraient pas vérifiés.
6. **Tests qui écrivent sur stdout sans `--nocapture`** : la sortie est cachée
   tant que le test réussit.
7. **Comparer des `f64` avec `assert_eq!` sur des calculs** : préférer une
   tolérance (`(a - b).abs() < 1e-9`) ; `assert_eq!` reste correct pour des
   valeurs exactes comme `2.5` ou `0.0`.

## 9. Exercices

Std uniquement. Remplacez chaque `todo!()` de `src/lib.rs`.

### Exercice 1 — `normalize`

```rust
pub fn normalize(s: &str) -> String
```

Rogner (`trim`), passer en minuscules (`to_lowercase`, Unicode), puis
remplacer chaque run contigu de `char::is_whitespace` par un unique `' '`.
Entrée vide ou uniquement blanche -> `""`.

### Exercice 2 — `chunk_size`

```rust
pub fn chunk_size(total: usize, chunks: usize) -> Result<usize, String>
```

- `chunks == 0` -> `Err(String::from("zero chunks"))` ;
- sinon `Ok(total / chunks + usize::from(total % chunks != 0))`.

### Exercice 3 — `is_palindrome`

```rust
pub fn is_palindrome(s: &str) -> bool
```

Insensible à la casse, en ignorant les caractères non alphanumériques
(`char::is_alphanumeric`) ; une chaîne sans caractère alphanumérique -> `true`.

### Exercice 4 — `factorial`

```rust
pub fn factorial(n: u32) -> Option<u64>
```

`None` si `n > 20` (21! déborde `u64`), sinon `Some(n!)` avec `0! == 1`.

### Exercice 5 — Auto-discipline : tests unitaires supplémentaires

Sans modifier les tests fournis, ajoutez **au moins 3 tests unitaires** dans
un module `#[cfg(test)] mod tests` de `src/lib.rs` (cas limites, propriétés
d'idempotence, valeurs extrêmes, etc.). Ce point n'est pas vérifié
automatiquement : c'est un entraînement à écrire ses propres tests.

## 10. Vérification

Depuis `chapitre-13-tests-formatage-clippy` :

```powershell
.\verify.ps1
```
