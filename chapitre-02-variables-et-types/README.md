# Chapitre 2 — Variables, types primitifs & mutabilité

Ce chapitre pose les bases du système de types Rust : immuabilité par défaut,
shadowing, inférence, types scalaires, tableaux, slices, constantes et conversions.
Le but n'est pas de mémoriser chaque type, mais de comprendre comment le
compilateur prouve la sûreté des valeurs avant l'exécution.

## 1. `let` et `let mut`

En Rust, une variable est **immuable par défaut** :

```rust
let x = 10;
// x = 11; // erreur de compilation : cannot assign twice to immutable variable
let mut y = 10;
y = 11;    // ok : réassignation explicite
```

`mut` s'applique à la **liaison**, pas au type. Pour modifier une valeur à
travers une référence, le paramètre doit être `&mut T` et l'appelant doit
déclarer la variable `mut` :

```rust
fn increment(v: &mut i32) { *v += 1; }
let mut n = 0;
increment(&mut n);
```

Le compilateur signale `unused_mut` si vous déclarez `mut` sans jamais muter :
un excellent garde-fou contre les annotations superflues.

## 2. Shadowing ≠ réassignation

On peut **redéclarer** un `let` avec le même nom, y compris en changeant de
type. C'est du *shadowing* (« mise à l'ombre »), pas une mutation :

```rust
let nombre = "42";          // &str
let nombre = nombre.parse::<u32>().unwrap(); // u32 : nouvelle liaison
let nombre = nombre + 1;    // u32
```

Différence essentielle :

| | `let mut` (réassignation) | `let` à nouveau (shadowing) |
|---|---|---|
| Type | doit rester identique | peut changer |
| Mutabilité requise | oui | non |
| Portée | même liaison | nouvelle liaison, jusqu'à la fin du bloc courant |
| Effet après un bloc | la valeur mutée survit | la valeur masquée est restaurée à la sortie du bloc |

Le shadowing est idiomatique pour transformer une valeur en plusieurs étapes
tout en gardant le même nom, sans `mut`.

## 3. Inférence et annotations

Le compilateur déduit les types à partir des littéraux et des utilisations :

```rust
let a = 42;        // i32 par défaut pour les entiers
let b: u8 = 42;    // annotation explicite
let c = 3.14;      // f64 par défaut pour les flottants
let d: f32 = 3.14;
```

Si l'inférence échoue (ex. `"42".parse()` sans contexte), le compilateur
demande une annotation. Les littéraux acceptent les séparateurs `_`, les
préfixes `0x` (hexadécimal), `0o` (octal), `0b` (binaire) et les suffixes
(`255u8`, `1_000_000u32`).

## 4. Types scalaires

| Catégorie | Types | Remarques |
|---|---|---|
| Entiers signés | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | complément à deux ; `i32` par défaut |
| Entiers non signés | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | `u8` = 0..=255 ; `usize` pour les tailles/indexs |
| Flottants | `f32`, `f64` | IEEE 754 ; `f64` par défaut, précision ~15 chiffres |
| Booléen | `bool` | `true` / `false`, 1 octet |
| Caractère | `char` | **scalaire Unicode** sur 4 octets : `'é'`, `'🦀'`, `'\n'` |

`isize` / `usize` ont la largeur du pointeur (32 ou 64 bits) : ils servent aux
indexations et aux `len()`. Un `char` Rust n'est **pas** un octet ni un `u16`
(comme en JS/Java) : `'🦀'` est un seul `char`, mais occupe 4 octets en UTF-8
dans une chaîne.

### Comparaison avec les autres langages

| Langage | Entiers | Flottants | Caractère / chaîne | Mutabilité par défaut |
|---|---|---|---|---|
| Rust | `i8..i128`, `u8..u128`, `isize/usize` | `f32`, `f64` | `char` (Unicode 4 o) / `&str`, `String` (UTF-8) | immuable (`let mut`) |
| C | `char`, `short`, `int`, `long` (taille plateforme) | `float`, `double` | `char` (octet) / `char*` | mutable |
| C++ | `int8_t..int64_t`, `size_t` | `float`, `double` | `char` / `std::string` (octets) | mutable (`const` pour figer) |
| Go | `int8..int64`, `uint8..uint64`, `int`, `uint`, `uintptr` | `float32`, `float64` | `rune` (int32) / `string` (UTF-8) | mutable |
| Java / Kotlin | `byte`, `short`, `int`, `long` (signés uniquement) | `float`, `double` | `char` (UTF-16) / `String` | mutable (`val` = immuable en Kotlin) |
| Python | `int` (précision arbitraire) | `float` (= f64) | `str` (code points) | mutable |
| JS / TS | `number` (= f64, y compris entiers) | `number` | `string` (UTF-16) | mutable (`const` fige la liaison) |
| PHP | `int` (signé, 64 bits usuel) | `float` | `string` (octets) | mutable |

Rust se rapproche de C/C++ pour le contrôle de la taille exacte, mais ajoute
des types non signés explicites comme en Go et rejette les conversions
implicites entre types numériques.

## 5. Tuples, tableaux et slices

```rust
let point: (i32, i32) = (3, 4);
let (x, y) = point;              // destructuration
let premier = point.0;           // accès par index

let tab: [u8; 3] = [10, 20, 30]; // tableau de taille fixe, sur la pile
let len = tab.len();             // 3
let vue: &[u8] = &tab[1..3];     // slice : vue contiguë, longueur dynamique
```

- Le **tableau** `[T; N]` a une taille connue à la compilation ; `N` fait
  partie de son type (`[u8; 3]` ≠ `[u8; 4]`).
- La **slice** `&[T]` est une paire (pointeur + longueur), analogue à
  `[]T` en Go ou `std::span<T>` en C++20 : elle permet d'écrire une fonction
  générique sur n'importe quelle longueur, comme `pub fn f(values: &[f64])`.
- Un `Vec<T>` (vu au chapitre 8) est un tableau redimensionnable sur le tas ;
  on lui passe souvent `&vec` là où une slice est attendue (coercion).
- L'indexation `tab[i]` panique si `i >= tab.len()` : pas d'accès hors bornes,
  même en mode release (contrairement au C/C++). `tab.get(i)` retourne
  `Option<&T>` pour un accès sans panique.

## 6. `const` et `static`

```rust
const MAX_TEMP: f64 = 100.0;      // valeur compilée en place, sans adresse fixe
static APP_NAME: &str = "demo";   // une seule instance en mémoire, adresse fixe
```

| | `const` | `static` |
|---|---|---|
| Nombre d'instances | dupliqué à chaque usage | une seule adresse mémoire dans le programme |
| Adresse | non garantie | garantie (`&APP_NAME` a une adresse stable) |
| Mutabilité | jamais mutable | `static mut` existe mais est dangereux (data race) ; utiliser `OnceLock` / atomiques |

Les deux exigent une initialisation **constante** (pas un appel de fonction
exécuté au runtime). Par convention, les noms sont en `SCREAMING_SNAKE_CASE`.

## 7. Cast `as` vs `try_from`

```rust
let x: i32 = -1;
let y: u8 = x as u8;                       // 255 : tronquage / wrapping silencieux !
let z: Result<u8, _> = u8::try_from(x);    // Err(TryFromIntError) : conversion sûre
```

`as` effectue une conversion **infaillible mais potentiellement perteuse** :
tronquage des entiers (`300u16 as u8 == 44`), réinterprétation de signe,
perte de précision `f64 → i32`, `NaN as i32 == 0`. Il est pratique pour les
casts de taille maîtrisée (ex. `usize → u64`), mais dangereux sur des données
externes.

`TryFrom` / `TryInto` (dans `std::convert`, importable via `use std::convert::TryFrom;`
ou accessible par chemin complet) renvoie un `Result` : on **doit** traiter
l'échec. Pour les opérations arithmétiques, Rust propose aussi les variantes
vérifiées sur les entiers : `checked_add`, `checked_sub`, `checked_mul`,
`checked_div`, `saturating_add`, `wrapping_add`, etc.

## 8. Débordement : debug vs release

En **debug** (`cargo build`, `cargo test`), un débordement arithmétique sur un
entier **panique** immédiatement. En **release** (`cargo build --release`), le
compilateur utilise par défaut le *wrapping* (arithmétique modulo 2^N), comme
en C pour les entiers non signés — sauf si `overflow-checks = true` est activé
dans le profil.

Conséquence : ne jamais faire confiance au comportement de release pour
détecter un débordement. Utilisez explicitement `checked_*` et `Option` (ou
`Result`) lorsque la limite du type fait partie du contrat métier.

## 9. Pièges classiques

1. **`as` pour valider une entrée** : `255u16 as u8` donne `255` mais
   `256u16 as u8` donne `0` sans erreur. Préférer `try_from` dès que la valeur
   peut dépasser la cible.
2. **`i` et `u` mélangés** : Rust interdit `let a: u8 = 1; let b = a + 1i8;`
   (pas de promotion implicite contrairement à C/Java/JS). Convertir
   explicitement, ou laisser l'inférence choisir `u8` pour `a + 1`.
3. **`usize` vs `u32`** : `len()` et les index sont `usize` ; une conversion
   `as usize` est correcte sur 64 bits, mais `usize as u32` peut tronquer.
4. **`NaN` et comparaisons** : `f64::NAN == f64::NAN` est `false`, et
   `NaN < x` comme `NaN > x` sont `false`. Pour filtrer les valeurs
   numériques exploitables, vérifier `is_finite()` (exclut `NaN` et les
   infinis).
5. **`char` ≠ octet** : `'é' as u8` ne compile pas ; la taille d'un `char` est
   4 octets, et indexer une `&str` par un entier est interdit (les frontières
   de caractères UTF-8 sont variables).
6. **Confondre `mut` et shadowing** : `let x = 1; let x = x + 1;` est parfaitement
   valide sans `mut`; ajouter `mut` sans réassigner déclenche un warning clippy.

## 10. Exercices

Implémentez chaque fonction dans `src/lib.rs` en remplaçant `todo!()`.
Std uniquement, aucune dépendance externe.

### Exercice 1 — `celsius_to_fahrenheit`

```rust
pub fn celsius_to_fahrenheit(c: f64) -> f64
```

Retourne `c * 9.0 / 5.0 + 32.0`, sans arrondi ni validation.

### Exercice 2 — `safe_add`

```rust
pub fn safe_add(a: u8, b: u8) -> Option<u8>
```

`Some(a + b)` si la somme tient dans `u8`, `None` en cas de débordement
(`> 255`). Cas limites : `(0, 255)`, `(100, 155)`, `(1, 255)`, `(255, 255)`.

### Exercice 3 — `classify_sign`

```rust
pub fn classify_sign(n: i32) -> &'static str
```

`"negatif"` si `n < 0`, `"zero"` si `n == 0`, `"positif"` si `n > 0`.

### Exercice 4 — `swap`

```rust
pub fn swap(a: &mut i32, b: &mut i32)
```

Échange les deux valeurs en place ; ne retourne rien. Cas limites : valeurs
négatives, valeurs égales, `i32::MIN` / `i32::MAX`.

### Exercice 5 — `rgb_to_hex`

```rust
pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String
```

Retourne `"#RRGGBB"` en hexadécimal **majuscule**, exactement 2 chiffres par
composante (padding avec `0`). Exemples : `(0, 0, 0)` → `"#000000"`,
`(255, 255, 255)` → `"#FFFFFF"`, `(10, 11, 15)` → `"#0A0B0F"`.

### Exercice 6 — `area_checked`

```rust
pub fn area_checked(w: u32, h: u32) -> Option<u32>
```

`Some(w * h)` si le produit tient dans `u32`, `None` sinon. `0` multiplié par
n'importe quoi donne `Some(0)`.

## 11. Vérifier le chapitre

Depuis `chapitre-02-variables-et-types` :

```powershell
.\verify.ps1
```

Le script contrôle le formatage (`cargo fmt --check`), les warnings
(`cargo clippy --all-targets -- -D warnings`), les tests visibles puis les
tests cachés.
