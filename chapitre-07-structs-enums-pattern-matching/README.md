# Chapitre 7 — Structs, enums & pattern matching

Nous avons les types de base, le contrôle de flux et l'ownership. Il manque la
façon de **modéliser des données** : regrouper des champs (`struct`), exprimer
des états alternatifs (`enum`) et les décomposer sûrement (_pattern matching_).
C'est ici que Rust se rapproche des `record`/`data class` de Kotlin, des
`struct`/`enum` de Go et des `sealed class` — avec une exhaustivité garantie.

## 1. Les trois formes de `struct`

```rust
struct Point { x: i32, y: i32 }  // struct nommée
struct Couleur(u8, u8, u8);      // struct tuple
struct Unite;                    // struct unitaire (sans champ)

let p = Point { x: 1, y: 2 };
let c = Couleur(255, 0, 0);
let _ = Unite;
```

- Les champs sont **privés par défaut** ; `pub` sur la structure ne rend pas
  ses champs publics, il faut `pub` sur chaque champ (ou sur le champ seul).
- `p.x` fonctionne comme en C/Go/Java ; pas de `getX()` systématique.
- `#[derive(Debug)]` permet `{:?}` (indispensable dans les tests et `dbg!`).
- `#[derive(Clone)]` fournit `.clone()` ; `#[derive(Copy)]` pour les structs
  dont tous les champs sont `Copy`.
- `#[derive(PartialEq, Eq)]` fournit `==` / `!=` (`Eq` marque une égalité
  réflexive, sans `NaN`). `PartialOrd`/`Ord` ajoutent les comparaisons et le
  tri ; `Hash` permet l'usage comme clé de `HashMap`.

| Langage | Équivalent de `struct` nommée | Équivalent de `enum` |
|---|---|---|
| Rust | `struct` | `enum` à variantes (avec données), exhaustif |
| C | `struct` | `enum` (entiers seulement) |
| C++ | `struct` / `class` | `enum class` (pas de données par variante) |
| Go | `struct` | `iota` constants (pas d'ADT) |
| Java / Kotlin | `class` / `data class` | `enum class` / `sealed class` |
| Python | `dataclass` | `Enum` / `Union` |
| JS / TS | objet / `interface` | union discriminée |
| PHP | class / readonly class | enum (depuis 8.1) |

## 2. `enum` : somme de variantes

Contrairement aux `enum` de C/C++/Go/Java (simples entiers nommés), un `enum`
Rust est un **type algébrique somme** : chaque variante peut porter ses propres
données, de type et d'arity différents :

```rust
enum Message {
    Quitte,
    Texte(String),
    Deplacement { x: i32, y: i32 },
}
```

Une seule valeur `Message` occupe la taille de sa plus grande variante (+ un
discriminant optimisé par le compilateur). Aucun `null`, aucun pointeur
d'erreur : l'état est **encodé dans le type**.

En C, on simule cela avec un `struct { Type t; union { ... } u; }` et l'on doit
vérifier manuellement que `t` correspond à la bonne branche de l'union. En Rust,
le `match` rend cette vérification obligatoire et exhaustive.

### `Option<T>` et `Result<T, E>`

Deux enums de la bibliothèque standard sont omniprésents :

```rust
enum Option<T> { None, Some(T) }
enum Result<T, E> { Ok(T), Err(E) }
```

Ils remplacent `null` / `nullptr` / `None` / `undefined` et les exceptions ou
codes de retour :

- `Option<T>` : une valeur présente ou absente. Pas de `NullPointerException`
  ni de `NoneType has no attribute` : il faut **déstructurer** avant d'accéder
  à `T`.
- `Result<T, E>` : une opération qui peut échouer, avec le type de l'erreur
  explicite (chapitre 11 en détail).

Méthodes courantes : `unwrap_or(default)`, `unwrap_or_else(|| ...)`, `map`,
`and_then`, `is_some`, `is_none`, `ok_or`, `?`.

> Piège : `unwrap()` panique sur `None`/`Err`. Utile en prototype ou dans un
> test, à éviter dans le code de production.

## 3. `match` exhaustif et motifs

`match` teste une valeur contre des motifs, dans l'ordre :

```rust
match opt {
    Some(v) if v > 0 => "positif",
    Some(_) => "non positif",
    None => "absent",
}
```

- **Exhaustivité** : tous les cas doivent être couverts, sinon erreur de
  compilation. Ajouter une variante à un `enum` fait échouer tous les `match`
  qui ne la traitent pas : un formidable filet de sécurité lors des refactorings.
- **Joker `_`** : couvre tout le reste sans lier la valeur. Attention, il peut
  masquer l'oubli d'une nouvelle variante : on ne l'utilise que pour un
  « vrai » cas par défaut.
- **Gardes `if`** : conditions supplémentaires sur un bras.
- **`|`** : alternative (`Status::Draft | Status::Published => ...`).
- **Liaison `x`** : capture la valeur (`Some(x)`), par move si `T` n'est pas
  `Copy`, ou par référence avec `Some(ref x)` / `match &opt`.
- **Destructuration** : `Point { x, y }`, `Couleur(r, g, b)`, `(a, b)`,
  `..` pour ignorer les champs restants.

## 4. `if let`, `let else`, `matches!`

Quand un seul motif intéresse et que les autres sont ignorés :

```rust
if let Some(v) = opt {
    // utilise v
}

let Some(v) = opt else {
    return; // ou panic!, continue, break...
};
// v est disponible ici, `opt` a été consommé

let est_publie = matches!(status, Status::Published);
```

| Forme | Quand l'utiliser |
|---|---|
| `match` | plusieurs cas, exhaustivité requise |
| `if let` | un seul cas, suite normale inchangée |
| `let else` | « déstructurer ou sortir immédiatement » (évite l'imbrication) |
| `matches!` | simple test booléen sur un motif (équivalent de `instanceof` / `is`) |

`let else` est particulièrement idiomatique dans une fonction qui retourne
`Option`/`Result`, en remplacement d'un `if opt.is_none() { return None; }`
suivi d'un `opt.unwrap()`.

## 5. Méthodes, `&self`, `&mut self` et fonctions associées

`impl` attache des fonctions à un type :

```rust
impl Point {
    fn nouveau(x: i32, y: i32) -> Self { Self { x, y } } // fonction associée
    fn norme_carree(&self) -> i32 { self.x * self.x + self.y * self.y }
    fn translate(&mut self, dx: i32) { self.x += dx; }
    fn consomme(self) -> i32 { self.x } // prend possession
}
```

- `&self` : emprunt partagé (lecture), équivalent du `this` constant en C++ ou
  du receiver `self` en Go/Python (mais la mutabilité est vérifiée par le
  borrow checker).
- `&mut self` : emprunt exclusif (mutation) ; l'appelant doit déclarer la
  variable `mut`.
- `self` (par valeur) : prend possession, par exemple pour `into_*`.
- Pas de `this` implicite : le premier paramètre est **toujours explicite**.
- `Self` dans l'`impl` désigne le type courant (commode pour les constructeurs).
- Les fonctions associées sans `self` (`Point::nouveau`) jouent le rôle des
  constructeurs statiques de Java/Kotlin ou des factory functions de Go.

> Piège : une méthode `&mut self` ne peut pas être appelée sur une variable non
> `mut`, ni pendant qu'une référence partagée vers le même objet est active
> (règles du chapitre 5).

## 6. Pièges classiques

1. **Oublier `pub` sur un champ** : la structure est publique mais ses champs
   restent inaccessibles depuis `tests/`.
2. **Oublier `#[derive(Debug, Clone, PartialEq)]`** : `assert_eq!` exige
   `Debug` et `PartialEq` ; `Clone` est souvent commode pour les tests.
3. **`match` non exhaustif** : le compilateur liste les variantes manquantes ;
   préférer les traiter explicitement plutôt que de poser `_` hâtivement.
4. **`_` vs variable** : `_` ne lie rien et n'empêche pas le drop ; `x` lie la
   valeur et peut la déplacer.
5. **Comparer des `String` avec `==`** : cela compare les octets (Unicode
   exact), pas une normalisation linguistique ; pour une chaîne insensible à la
   casse ASCII, `eq_ignore_ascii_case`.
6. **Confondre `Debug` et `Display`** : `{:?}` donne `Published`, `{}` ne
   compile pas sur un `enum` sans implémentation manuelle de `Display`.

## 7. Exercices

Implémentez dans `src/lib.rs` en remplaçant chaque `todo!()`. Std uniquement.
Les types `Status` et `Article` et leurs `#[derive]` sont déjà définis.

### Exercice 1 — `next_status`

```rust
pub fn next_status(s: Status) -> Status
```

`Draft` → `Published`, `Published` → `Archived`, `Archived` → `Archived`.

### Exercice 2 — `is_published`

```rust
pub fn is_published(a: &Article) -> bool
```

`true` si et seulement si `a.status == Status::Published`.

### Exercice 3 — `parse_status`

```rust
pub fn parse_status(s: &str) -> Option<Status>
```

`"draft"`, `"published"`, `"archived"` (insensible à la casse ASCII), sinon
`None`. Ni trim ni tolérance aux espaces.

### Exercice 4 — `summarize`

```rust
pub fn summarize(a: &Article) -> String
```

Retourne exactement `"{title} [{status:?}] {views} vues"` : par exemple
`"Titre [Published] 12 vues"`.

### Exercice 5 — `unwrap_or_default`

```rust
pub fn unwrap_or_default(o: Option<i32>) -> i32
```

La valeur contenue, ou `0` pour `None`.

### Exercice 6 — `status_label`

```rust
pub fn status_label(s: &Status) -> &'static str
```

`"Brouillon"`, `"Publié"` ou `"Archivé"` selon la variante.

## 8. Vérifier le chapitre

Depuis `chapitre-07-structs-enums-pattern-matching` :

```powershell
.\verify.ps1
```
