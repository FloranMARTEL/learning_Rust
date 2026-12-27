# Chapitre 10 — Traits & génériques

Jusqu'ici nous avons écrit des fonctions sur des types concrets. Ce chapitre
introduit la **généricité** : écrire une fois un code qui fonctionne pour
plusieurs types, tout en conservant la vérification à la compilation et sans
coût d'exécution. En Rust, cette abstraction s'appuie sur deux piliers : les
**traits** (contrats de comportement) et les **génériques** (paramètres de
type).

## 1. `trait` et `impl Trait for Type`

Un `trait` définit un ensemble de méthodes qu'un type doit fournir. C'est
l'équivalent conceptuel d'une **interface Java / Kotlin**, d'une **interface
Go** ou d'une **classe abstraite C++** — mais sans héritage de classes, sans
`virtual` obligatoire et sans dispatch à l'exécution par défaut.

```rust
pub trait Summary {
    fn summary(&self) -> String;
}
```

On implémente ensuite le trait pour un type concret avec
`impl Summary for Article { ... }`. Le compilateur vérifie que toutes les
méthodes requises sont présentes : une interface Go est satisfaite
*implicitement* (structurale), un `trait` Rust est implémenté *explicitement*
(nominal), comme en Java (`implements Summary`).

Un trait peut aussi fournir des **méthodes par défaut** (corps commun aux
implémentations) et exiger des **types associés** (`type Item;`, vu avec
`Iterator` au chapitre 8) ou des constantes associées.

> Différence avec Go : une interface Go regroupe des méthodes et tout type
> possédant ces méthodes la satisfait automatiquement. En Rust, il faut écrire
> `impl Summary for Article`, ce qui permet d'implémenter un trait défini dans
> une autre crate pour un type défini dans la nôtre (et évite les conflits
> d'implémentations entre crates indépendantes).

## 2. Les traits dérivés (`#[derive(...)]`)

Plutôt que d'écrire à la main du code répétitif, Rust peut générer
automatiquement certaines implémentations :

| Trait dérivé | Effet | Équivalent |
|---|---|---|
| `Debug` | formatage `{:?}` pour le débogage | `repr` Python, `toString` Java (mais pour debug) |
| `Clone` | `.clone()` explicite (copie potentiellement profonde) | copie explicite / `copy()` Kotlin |
| `Copy` | copie implicite bit à bit (types sans allocation) | types valeur C / `int` Go |
| `Default` | `T::default()` (0, `""`, `Vec::new`, …) | valeur zéro Go |
| `PartialEq`, `Eq` | `==` / `!=` ; `Eq` = relation d'équivalence réflexive | `equals` Java, `__eq__` Python |
| `PartialOrd`, `Ord` | `<`, `>`, `sort()` ; `Ord` = ordre total | `Comparable` Java, `cmp` Go |
| `Hash` | utilisable comme clé de `HashMap` / `HashSet` | `__hash__` Python |

`Copy` exige que tous les champs soient `Copy` ; `Clone` peut toujours être
dérivé si tous les champs sont `Clone`. `Eq` ne peut pas être dérivé pour un
type contenant un `f64` (à cause de `NaN`), mais `PartialEq` le peut.

## 3. Les traits standards à connaître

| Trait | Rôle | Point clé |
|---|---|---|
| `Clone` | duplication explicite | `.clone()` n'est pas gratuit si le type possède (`String`, `Vec`) |
| `Default` | valeur par défaut | `..Default::default()` dans un literal de struct |
| `Debug` | `{:?}` / `{:#?}` | affichage technique, dérivable |
| `Display` | `{}` | affichage utilisateur, **non dérivable**, à implémenter soi-même |
| `PartialEq` / `Eq` | égalité | `Eq` marque une égalité réflexive, symétrique, transitive |
| `PartialOrd` / `Ord` | comparaison | `Ord` garantit un ordre total (utile pour `BTreeMap`, `sort`) |
| `From<A> for B` | conversion infaillible `B::from(a)` | donne **gratuitement** `Into<B> for A` (implémentation réciproque dans `core`) |
| `Deref` | déréférencement `*` et *deref coercion* | `&String` s'utilise là où `&str` est attendu ; `Box<T>` se comporte comme `T` |
| `Drop` | nettoyage à la sortie de portée | `fn drop(&mut self)`, appelé automatiquement, **jamais appeler explicitement** |

`From`/`Into` est le mécanisme qui permet d'écrire `?` sur différents types
d'erreurs (chapitre 11) : `?` applique `From` pour convertir l'erreur vers le
type de retour. `Deref` explique pourquoi `&vec` est accepté par une fonction
prenant `&[T]`. `Drop` est le pendant RAII de la destruction en C++ (mais sans
`delete` manuel et avec les règles d'ownership du chapitre 5).

> Piège : `Deref` est pour l'emprunt (`&T` -> `&U`), pas pour le transfert de
> propriété ; et implémenter `Drop` interdit de déplacer des champs hors de
> `self` dans une méthode qui consomme `self`.

## 4. Génériques, bornes et clauses `where`

Une fonction générique paramètre un ou plusieurs types :

```rust
pub fn identite<T>(valeur: T) -> T {
    todo!()
}
```

Sans borne, `T` est opaque : on ne peut que le déplacer ou l'emprunter. On
ajoute des **bornes** pour autoriser les opérations :

- `T: Summary` -> appeler `value.summary()` ;
- `T: PartialOrd + Copy` -> comparer et copier sans emprunt ;
- `T: std::ops::Add<Output = T> + Copy` -> utiliser `a + b`.

Quand la liste s'allonge, la clause `where` reste plus lisible :

```rust
pub fn combiner<A, B>(a: A, b: B) -> String
where
    A: std::fmt::Display,
    B: std::fmt::Display,
{
    todo!()
}
```

Côté performances, Rust utilise la **monomorphisation** : le compilateur
génère une version spécialisée de la fonction pour chaque couple de types
concrets. C'est le modèle des **templates C++**, à la différence près que les
bornes sont vérifiées *avant* l'instanciation (erreurs bien plus lisibles).
Les **generics Kotlin / Java** utilisent l'effacement de type (*type erasure*)
et des boîtes (`Integer`, `String`) : pas de spécialisation du code machine,
et les primitives ne peuvent pas être `T`. En Rust, `Vec<i32>` est un vrai
tableau contigu d'entiers, sans boxing.

## 5. `dyn Trait` : polymorphisme dynamique et vtable

Par défaut, `fn f<T: Summary>(x: &T)` est statiquement dispatché. Pour
mélanger plusieurs types concrets dans une même collection ou un même slice,
on utilise un **objet trait** :

```rust
pub fn f(x: &dyn Summary) {
    todo!()
}
```

`&dyn Summary` est une *fat pointer* : un pointeur vers la valeur + un
pointeur vers une **vtable** (table de pointeurs de fonction générée pour le
type concret). Le choix de la méthode se fait à l'exécution, comme pour une
interface Java ou Go. Le coût : un appel indirect (pas d'inlining) et une
allocation si l'on possède l'objet (`Box<dyn Summary>`).

| | `T: Trait` (générique) | `dyn Trait` (objet trait) |
|---|---|---|
| Dispatch | compilation (monomorphisation) | exécution (vtable) |
| Types mélangés | non (un seul `T` par appel) | oui (`&[&dyn Summary]`) |
| Taille connue | oui | non (`Sized` absent, donc derrière `&`/`Box`) |
| Surcoût | taille du binaire | un pointeur de plus + appel indirect |

> `impl Trait` en **argument** (`fn f(x: impl Summary)`) est un sucre pour un
> générique `fn f<T: Summary>(x: T)`. En **retour**
> (`fn f() -> impl Summary`), le type concret est caché à l'appelant mais reste
> **unique et connu du compilateur** : pas de vtable. Pour retourner plusieurs
> types concrets, il faut `Box<dyn Summary>`.

## 6. Pièges classiques

1. **Mélanger `Debug` et `Display`** : `{}` exige `Display`, `{:?}` exige `Debug`. `Display` n'est pas dérivable.
2. **Oublier `Copy` sur une borne générique** : sans `Copy`, comparer puis retourner une valeur consommée échoue ; ajouter `+ Copy` ou emprunter.
3. **Vouloir stocker des types hétérogènes dans `Vec<T>`** : un `Vec` est homogène ; utiliser `Vec<&dyn Summary>` ou `Vec<Box<dyn Summary>>`.
4. **Confondre `fn f(x: impl Trait)` et `fn f(x: &dyn Trait)`** : le premier accepte un seul type par instanciation, le second accepte n'importe quel type implémentant le trait à chaque appel.
5. **`impl Trait` en retour impose un seul type concret** : `if cond { Article } else { Tweet }` ne compile pas ; il faut `Box<dyn Summary>`.
6. **Dériver `Eq` / `Ord` sur un type à `f64`** : impossible à cause de `NaN` ; utiliser `PartialEq` / `partial_cmp`.
7. **Ordonner des flottants avec `PartialOrd`** : `f64::NAN` n'est comparable à rien ; `largest` ne peut pas produire de résultat fiable avec `NaN`.

## 7. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui
satisfait le contrat. Std uniquement, aucune dépendance externe.

### Exercice 1 — `Summary` pour `Article`

```rust
impl Summary for Article {
    fn summary(&self) -> String
}
```

Retourne exactement `"{title}: {body}"` (format `Display`).

### Exercice 2 — `Summary` pour `Tweet`

```rust
impl Summary for Tweet {
    fn summary(&self) -> String
}
```

Retourne exactement `"@{username}: {text}"`.

### Exercice 3 — `summarize_all`

```rust
pub fn summarize_all<T: Summary>(items: &[T]) -> Vec<String>
```

Applique `summary()` à chaque élément dans l'ordre ; slice vide -> vecteur
vide. La fonction doit être générique sur `T: Summary` et accepter aussi bien
`&[Article]` que `&[Tweet]`.

### Exercice 4 — `largest`

```rust
pub fn largest<T: PartialOrd + Copy>(list: &[T]) -> Option<T>
```

`None` si `list` est vide, sinon `Some(max)` avec le plus grand élément selon
`PartialOrd`. Aucune valeur `NaN` n'est testée.

### Exercice 5 — `pair_sum`

```rust
pub fn pair_sum<T: std::ops::Add<Output = T> + Copy>(a: T, b: T) -> T
```

Retourne `a + b`. Doit fonctionner pour `i32`, `i64`, `u32`, `usize`, `f64`.

### Exercice 6 — `describe`

```rust
pub fn describe(value: &dyn std::fmt::Display) -> String
```

Retourne exactement `format!("{value}")` : utilise `Display`, jamais `Debug`.

### Exercice 7 — `concat_summaries`

```rust
pub fn concat_summaries(items: &[&dyn Summary]) -> String
```

Appelle `summary()` sur chaque objet trait dans l'ordre et joint les résultats
avec `" | "` ; slice vide -> `""`. Doit accepter un slice mêlant `&Article` et
`&Tweet`.

## 8. Vérification

Depuis `chapitre-10-traits-et-generiques` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
