# Chapitre 16 — Closures & itérateurs avancés

Les closures sont des fonctions anonymes qui peuvent **capturer** leur
environnement, et les itérateurs sont le moyen idiomatique de transformer des
suites de valeurs sans écrire de boucles explicites. Ensemble, ils permettent
un code concis, sans allocation intermédiaire et sans surcoût à l'exécution.

## 1. Syntaxe des closures

```rust
let double = |x: i32| x * 2;
let sum = |a: i32, b: i32| -> i32 { a + b };
```

Les types des paramètres et du retour sont souvent **inférés** par le
compilateur. Le corps sans accolades retourne implicitement l'expression ;
avec accolades, il faut `return` ou une expression finale.

> Analogies : lambdas C++ `[](int x) { return x * 2; }`, lambdas Java
> `x -> x * 2`, Kotlin `{ x -> x * 2 }`, flèches JS `x => x * 2`, `lambda x: x * 2`
> Python. En Rust, la particularité est que la **capture** est contrôlée par le
> système d'ownership et de borrowing, pas par une copie implicite.

## 2. Capture : référence, mutable, valeur (`move`)

Une closure capture les variables du contexte de la façon la moins contraignante
possible, choisie par le compilateur :

| Capture | Déclencheur | Trait |
|---|---|---|
| `&T` (lecture) | lire une variable sans la modifier | `Fn` |
| `&mut T` (mutation) | modifier une variable capturée | `FnMut` |
| `T` (déplacement) | consommer la valeur, ou mot-clé `move` | `FnOnce` (ou `Fn`/`FnMut` si `T: Copy`) |

```rust
let n = 5;
let f = |x| x + n;        // capture &n
let mut total = 0;
let mut acc = |x| total += x; // capture &mut total
let g = move |x| x + n;   // déplace n dans la closure (copie ici car i32: Copy)
```

`move` est obligatoire pour :

- envoyer une closure à `thread::spawn` ou `tokio::spawn` (elle doit posséder
  ses données, car la durée de vie de la pile d'origine n'est pas garantie) ;
- retourner une closure qui référence une variable locale (`make_adder`).

Chaque closure a un **type anonyme unique** : deux closures au même corps ont
des types distincts. Pour les stocker ensemble, il faut `dyn Fn(...)` ou
`Box<dyn Fn(...)>`.

## 3. Les traits `Fn`, `FnMut`, `FnOnce`

Ces trois traits décrivent *comment* une closure peut être appelée :

- `Fn` : appelable plusieurs fois sans muter son environnement (`(&self)`) ;
- `FnMut` : appelable plusieurs fois, mais peut muter son environnement
  (`(&mut self)`) — `Vec::sort_by_key`, `Iterator::map` ;
- `FnOnce` : appelable **une seule fois**, car elle consomme une valeur capturée
  (`(self)`) — `Option::map_or_else`, `thread::spawn`.

La hiérarchie est `Fn: FnMut: FnOnce` : une `Fn` est aussi `FnMut` et `FnOnce`.
Une `FnOnce` ne peut pas être appelée deux fois, ce que le compilateur vérifie.

## 4. Closures comme paramètres

Trois façons d'accepter une closure :

```rust
fn applique<F: Fn(i32) -> i32>(v: &[i32], f: F) -> Vec<i32> { todo!() }
fn applique_impl(v: &[i32], f: impl Fn(i32) -> i32) -> Vec<i32> { todo!() }
fn applique_dyn(v: &[i32], f: &dyn Fn(i32) -> i32) -> Vec<i32> { todo!() }
```

Les deux premières sont équivalentes (générique monomorphisé, dispatch statique,
zéro surcoût). La troisième utilise une vtable (dispatch dynamique), utile pour
stocker plusieurs stratégies dans une collection.

> En C++, `std::function` fait du type effacé (vtable + allocation possible),
> tandis qu'un paramètre template reste inline. En Rust, `impl Fn` est le
> pendant du template (statique) et `&dyn Fn` le pendant de `std::function`
> (dynamique). En Java/Kotlin, les lambdas sont converties en interfaces
> fonctionnelles (`Function<T,R>`), donc toujours via une indirection.

## 5. `Iterator` avancé

Un itérateur produit des éléments **à la demande** via `next() -> Option<Item>`.
Les adaptateurs sont *lazy* : rien ne s'exécute jusqu'à un consommateur
(`collect`, `for`, `sum`, `fold`, `count`…).

| Adaptateur | Rôle |
|---|---|
| `map` | transforme chaque élément (1 -> 1) |
| `filter_map` | transforme **et** filtre (`Option<T>` : `None` écarté) |
| `flat_map` | produit plusieurs éléments par entrée et aplatit |
| `fold` / `try_fold` | réduit la suite en une valeur (avec court-circuit pour `try_fold`) |
| `zip` | associe deux itérateurs, s'arrête au plus court |
| `enumerate` | ajoute l'index `(usize, Item)` |
| `take_while` | s'arrête au premier élément qui ne satisfait pas le prédicat |
| `collect::<Result<Vec<_>, _>>()` | collecte un `Iterator<Item = Result<T, E>>` en `Result<Vec<T>, E>` (s'arrête à la première `Err`) |

`IntoIterator` est le trait qui permet de passer un `Vec<T>`, un `&[T]`, un
`HashMap`, etc. à `for` ou à une fonction générique `I: IntoIterator<Item = ...>`.
`iter()` emprunte (`&T`), `into_iter()` consomme (`T`), `iter_mut()` emprunte
mutablement (`&mut T`).

> Piège classique : `map(|s| s.parse::<i32>())` produit un itérateur de
> `Result<i32, ParseIntError>`. `collect::<Vec<_>>()` donnerait un
> `Vec<Result<...>>`, alors que `collect::<Result<Vec<_>, _>>()` « transpose »
> la erreur vers l'extérieur et retourne `Result<Vec<i32>, ParseIntError>`.

## 6. Pièges classiques

1. **Closure qui sort de portée avec une référence** : `let f = || &local;` ne
   compile pas ; utiliser `move` pour posséder la valeur.
2. **`FnMut` appelé via une variable non `mut`** : une closure qui modifie son
   environnement doit être déclarée `let mut f = ...`.
3. **`collect` sans type cible** : le compilateur ne peut pas toujours inférer la
   collection ; écrire `collect::<Vec<_>>()` ou annoter la variable.
4. **Itérateur consommé deux fois** : `iter.next()` épuise l'itérateur ;
   recreer-le avec `into_iter()` ou utiliser `iter()` sur la collection.
5. **`zip` et longueurs différentes** : les éléments en trop du plus long sont
   silencieusement ignorés.
6. **Capturer une variable `Copy` par `move`** : `n` est copié, l'original reste
   utilisable ; pour un `String`, `move` déplace et l'original n'est plus
   utilisable.

## 7. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfait
le contrat. Std uniquement, aucune dépendance externe.

### Exercice 1 — `apply_all`

```rust
pub fn apply_all<F>(values: &[i32], f: F) -> Vec<i32>
where
    F: Fn(i32) -> i32,
```

Applique `f` à chaque élément de `values`, dans l'ordre ; slice vide -> vecteur
vide.

### Exercice 2 — `make_adder`

```rust
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32
```

Retourne une closure qui ajoute `n` à son argument (`make_adder(n)(x) == n + x`).

### Exercice 3 — `fold_strings`

```rust
pub fn fold_strings<I>(iter: I) -> String
where
    I: IntoIterator<Item = String>,
```

Joint les chaînes avec `", "` ; itérateur vide -> `""`, un seul élément ->
cet élément sans séparateur, ordre conservé.

### Exercice 4 — `collect_results`

```rust
pub fn collect_results(inputs: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError>
```

Parse chaque chaîne en `i32` via un itérateur puis `collect::<Result<Vec<_>, _>>()`
: `Ok(vec)` dans l'ordre si tout réussit, première `Err` sinon, `Ok(vec![])`
pour un slice vide.

### Exercice 5 — `unique_sorted`

```rust
pub fn unique_sorted<I>(iter: I) -> Vec<i32>
where
    I: IntoIterator<Item = i32>,
```

Trie puis dédoublonne : ordre croissant, sans doublons, vecteur vide si
l'itérateur est vide.

### Exercice 6 — `sum_pairs`

```rust
pub fn sum_pairs(a: &[i32], b: &[i32]) -> Vec<i32>
```

`a.iter().zip(b.iter()).map(|(x, y)| x + y).collect()`, s'arrêtant au plus
court des deux slices.

## 8. Vérification

Depuis `chapitre-16-closures-et-iterateurs-avances` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
