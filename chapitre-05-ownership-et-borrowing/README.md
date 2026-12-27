# Chapitre 5 — Ownership, borrowing & move

**C'est le cœur du cours.** Tout ce qui distingue Rust des autres langages
systèmes ou modernes découle de trois règles vérifiées à la compilation, sans
garbage collector et sans surcoût à l'exécution. Si vous comprenez ce chapitre,
la suite devient mécanique.

## 1. Pile (_stack_) et tas (_heap_)

La **pile** est une zone de mémoire LIFO, continue, de taille connue à la
compilation : les entiers, les `bool`, les `char`, les références et les
pointeurs y vivent. L'allocation et la libération y sont un simple déplacement
du pointeur de pile (quelques instructions CPU).

Le **tas** est une zone de taille dynamique, gérée par l'allocateur (`malloc` /
`free` en C, `new` / `delete` en C++). Une `String` ou un `Vec<T>` stocke sur la
pile un **descripteur** de trois mots (pointeur + capacité + longueur) qui
pointe vers des octets sur le tas :

```text
pile                     tas
┌──────────────┐         ┌─────┬─────┬─────┐
│ ptr ─────────┼────────►│ 'h' │ 'i' │ '!' │
│ len  = 3     │         └─────┴─────┴─────┘
│ cap  = 3     │
└──────────────┘
```

| Langage | Qui libère le tas ? | Quand ? |
|---|---|---|
| C | `free()` manuel | là où le programmeur l'écrit (fuites, double free, use-after-free) |
| C++ | destructeur / RAII (`std::unique_ptr`, `std::shared_ptr`) | fin de portée ou dernier propriétaire |
| Go / Java / Kotlin / Python / JS / PHP | garbage collector | à un moment non déterministe après perte de référence |
| **Rust** | **le compilateur insère la libération** | **à la fin de la portée du propriétaire, à un instant exact et connu** |

Rust n'a **pas de GC** : la libération est *déterministe*, exactement comme en
C++ avec RAII, mais sans compter à l'exécution les références (contrairement à
`std::shared_ptr`) ni risquer une double libération.

## 2. Les trois règles de l'ownership

1. **Chaque valeur a exactement un propriétaire** (_owner_).
2. **Il n'y a qu'un seul propriétaire à la fois.**
3. **Quand le propriétaire sort de portée, la valeur est détruite** (`Drop` est
   appelé, la mémoire du tas est libérée).

```rust
{
    let s = String::from("bonjour"); // s devient propriétaire
    // ... utilisation de s ...
} // fin de portée : s est détruit, le tas est libéré automatiquement
```

C'est le même principe que le RAII en C++ (`std::string`, `std::vector`,
`std::unique_ptr`) ou le `defer` en Go, à la différence que Rust **prouve à la
compilation** qu'aucune autre variable ne pointera vers cette mémoire après sa
libération.

> Pour les types `Copy` (entiers, `bool`, `char`, floats, tuples de `Copy`), il
> n'y a pas de tas à libérer : la « propriété » est triviale et se duplique
> automatiquement (voir § 4).

## 3. `move` : déplacer la propriété

```rust
let a = String::from("salut");
let b = a;          // move : la propriété passe de a à b
// println!("{a}"); // ERREUR : borrow of moved value: `a`
println!("{b}");    // ok
```

Il n'y a **pas de copie des octets du tas** : seul le descripteur (ptr/len/cap)
est recopié sur la pile, et `a` est invalidé par le compilateur. Cela évite que
les deux descripteurs ne libèrent deux fois le même bloc mémoire (double free
en C/C++).

Un `move` survient :

- à une affectation `let b = a;` ;
- lors du passage d'un `String` / `Vec` **par valeur** à une fonction ;
- au retour d'une fonction (la propriété est transférée à l'appelant) ;
- à l'insertion dans une collection (`v.push(s)` déplace `s`).

```
fn prendre(s: String) { … }   // prend possession : s est détruit à la fin
fn emprunter(s: &str) { … }   // emprunte : le propriétaire garde le contrôle
```

> Analogie Go : un `[]byte` partagé entre deux goroutines sans synchronisation
> peut être librement réécrit ; en Rust, le compilateur refuse tout accès
> concurrent non synchronisé. Analogie C++ : `std::move` transfère un
> `unique_ptr` et rend la source vide ; Rust fait le même transfert **par
> défaut** pour les types non-`Copy`, et l'interdiction d'utiliser la source
> est vérifiée statiquement.

## 4. `Copy` vs `Clone`

| | `Copy` | `Clone` |
|---|---|---|
| Mécanisme | copie bit à bit implicite | appel explicite de `.clone()` |
| Automatique ? | oui, à l'affectation / passage par valeur | non, toujours explicite |
| Coût | trivial (pile uniquement) | potentiellement cher (allocation du tas) |
| Exemples | `i32`, `u64`, `f64`, `bool`, `char`, `&T`, `(i32, i32)` | `String`, `Vec<T>`, `HashMap<…>` |

```rust
let x = 7;
let y = x;        // Copy : x reste utilisable
println!("{x} {y}");

let s = String::from("abc");
let t = s.clone(); // Clone : nouvelle allocation sur le tas
println!("{s} {t}");
```

Un type qui implémente `Drop` ne peut **pas** implémenter `Copy` (sinon il
serait détruit deux fois). `Clone` sur une `String` duplique réellement les
octets : c'est une opération à ne pas faire par réflexe, contrairement à
`strcpy`/`new String(...)` en C++/Java où la copie est souvent invisible.

## 5. Références : `&T` et `&mut T`

Emprunter, c'est accéder à une valeur **sans en prendre possession** :

```rust
fn longueur(s: &str) -> usize { s.chars().count() }

let nom = String::from("Ada");
let n = longueur(&nom);   // &String se convertit en &str (deref coercion)
println!("{nom}");        // toujours valide : aucune move
```

- `&T` : référence partagée (_shared_), **lecture seule**. On peut en avoir
  autant que l'on veut en même temps.
- `&mut T` : référence exclusive (_mutable_), **lecture et écriture**. Elle
  exclut toute autre référence (partagée ou mutable) sur la même valeur pendant
  sa durée de vie.

C'est la **règle d'exclusion mutuelle** :

> À tout instant, pour une valeur donnée, on a **soit** une référence mutable,
> **soit** un nombre quelconque de références partagées, **jamais les deux**.

```rust
let mut v = vec![1, 2, 3];
let a = &v;
let b = &v;        // ok : deux emprunts partagés
println!("{a:?} {b:?}");
let c = &mut v;    // ok ici : a et b ne sont plus utilisés (NLL)
c.push(4);
// println!("{a:?}"); // ERREUR : `a` emprunte `v` qui est empruntée mutablement
```

Conséquence importante : **pas de data race possible** en Rust sûr, même avec
des threads (le compilateur impose `Send`/`Sync`, chapitre 17), et pas
d'itération simultanée à une mutation d'un `Vec` (contrairement à un
`ConcurrentModificationException` en Java ou à l'UB en C++).

### NLL : Non-Lexical Lifetimes

Avant Rust 2018, un emprunt vivait jusqu'à la fin du bloc lexical. Depuis, le
compilateur (NLL) calcule la **dernière utilisation** de la référence :

```rust
let mut s = String::from("hi");
let r = &s;
println!("{r}");   // dernière utilisation de r : l'emprunt se termine ici
s.push('!');       // ok : plus aucun emprunt actif
println!("{s}");
```

C'est pourquoi les « erreurs de borrow checker » surprenantes se résolvent
souvent en réduisant la portée d'une référence (ou en la faisant tomber avant
la mutation), pas en ajoutant des `clone()` partout.

## 6. Slices : `&str` et `&[T]`

Une **slice** est une vue contiguë empruntée : (pointeur + longueur). C'est
exactement l'idée de `[]T` en Go ou `std::span<T>` en C++20.

```rust
let tab = [10, 20, 30, 40];
fn somme(s: &[i32]) -> i32 { s.iter().sum() }
assert_eq!(somme(&tab[1..3]), 50);
```

`&str` est une slice UTF-8 :

```rust
let phrase = String::from("bonjour le monde");
let mot: &str = &phrase[0..7];  // "bonjour" : index en OCTETS
```

Piège fondamental (déjà vu au chapitre 2, approfondi au chapitre 8) :
`&s[..i]` utilise des **index d'octets**, et couper au milieu d'un caractère
UTF-8 multi-octets panique. Pour découper par caractères, utiliser `.chars()`,
`.char_indices()` ou les méthodes `.get(..)` qui renvoient `Option<&str>`.

`&str` est le type d'emprunt idéal pour une fonction qui ne modifie pas une
chaîne : il accepte aussi bien un littéral `"abc"` (`&'static str`) qu'une
référence `&String` par coercion.

## 7. Références pendantes (_dangling references_)

Rust interdit de retourner une référence vers une valeur locale détruite :

```rust
fn mauvaise() -> &String {
    let s = String::from("local");
    &s  // ERREUR E0515 : `s` est détruite à la fin de la fonction
}
```

En C, retourner `&local` compile (avec un warning) et provoque un
use-after-free. En Rust, c'est une **erreur de compilation** : le compilateur
sait que la référence survivrait à son propriétaire. La solution est de
**retourner la valeur possédée** (`-> String`), pas une référence. C'est le
prélude direct au chapitre 6 sur les lifetimes.

## 8. Lire les erreurs du borrow checker

Message typique :

```text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/lib.rs:7:5
   |
5  | let r = &s;
   |         -- immutable borrow occurs here
6  | println!("{r}");
7  | s.push('!');
   | ^^^^^^^^^^^ mutable borrow occurs here
8  | println!("{r}");
   |           -- immutable borrow later used here
```

Méthode de lecture :

1. Repérer **la ligne qui crée l'emprunt conflictuel** (`-- borrow occurs here`).
2. Repérer **la dernière utilisation** de la référence (`-- later used here`) :
   l'emprunt vit jusqu'à cette ligne, pas jusqu'à la fin du bloc (NLL).
3. Choisir la bonne correction, dans cet ordre :
   - réorganiser pour que l'emprunt se termine avant la mutation ;
   - passer `&T` au lieu de `&mut T` si la mutation n'est pas nécessaire ;
   - faire un emprunt mutable **court** (`{ v.push(x); }`) puis réemprunter ;
   - seulement si le partage réel est requis, `.clone()` (ou un type de
     partage comme `Rc`/`RefCell`, chapitre 15).

Codes d'erreur utiles : `E0382` (use of moved value), `E0502` (emprunt mutable
pendant un emprunt partagé), `E0499` (deux emprunts mutables), `E0515`
(référence vers une valeur locale), `E0597` (valeur empruntée trop peu durable).

## 9. Analogies récapitulatives

| Concept | Rust | C++ | Go | Java / Kotlin | Python / JS |
|---|---|---|---|---|---|
| Libération | fin de portée (compilateur) | RAII / destructeur | GC | GC | GC (refcount en Python) |
| Transfert de propriété | `move` (implicite, source invalidée) | `std::move` (source valide mais vide) | partage de descripteur | références partagées | références partagées |
| Copie profonde | `.clone()` explicite | copie constructive / `.clone()` | `slices.Clone` | `.copyOf()` | `copy()` / `[...s]` |
| Emprunt mutable | `&mut T` exclusif | `T&` (pas d'exclusivité vérifiée) | pas de distinction | pas de distinction | pas de distinction |
| Vue sur tableau / chaîne | `&[T]` / `&str` | `span<T>` / `string_view` | `[]T` / `string` | pas de slice mutuelle | vue / slice |

## 10. Pièges classiques

1. **Utiliser une variable après `move`** : passer une `String` à une fonction
   qui la prend par valeur puis l'utiliser encore. Passer `&s` ou `s.clone()`.
2. **`clone()` systématique** : il masque le problème et coûte une allocation ;
   commencer par emprunter.
3. **Garder une référence partagée trop longtemps** : NLL aide, mais une
   référence stockée dans une variable réutilisée plus bas bloque la mutation.
4. **Cacher une `&mut` derrière une branche** : le compilateur analyse le
   flux de contrôle, pas seulement les lignes.
5. **Confondre `len()` et `.chars().count()`** : `len()` compte des octets.
6. **Vouloir « rendre » une référence reçue sans lifetime** : voir chapitre 6.

## 11. Exercices

Implémentez chaque fonction dans `src/lib.rs` en remplaçant `todo!()`.
Std uniquement. Pensez à **choisir le bon mode de passage** (possession,
emprunt partagé, emprunt mutable) avant d'écrire le corps : les signatures sont
fixées par le contrat et illustrent chaque cas.

### Exercice 1 — `take_and_return`

```rust
pub fn take_and_return(s: String) -> String
```

Prend possession de `s` et retourne `format!("{}!", s)`.

### Exercice 2 — `borrow_len`

```rust
pub fn borrow_len(s: &str) -> usize
```

Emprunte `s` sans prendre possession et retourne `s.chars().count()`
(nombre de caractères Unicode).

### Exercice 3 — `append_mut`

```rust
pub fn append_mut(target: &mut String, suffix: &str)
```

Ajoute `suffix` à la fin de `target` en place, sans prendre possession de
`suffix`.

### Exercice 4 — `longest_string`

```rust
pub fn longest_string(a: String, b: String) -> String
```

Prend possession des deux `String` et retourne la plus longue, mesurée en
**caractères Unicode** ; en cas d'égalité, retourne `a`.

### Exercice 5 — `filter_owned`

```rust
pub fn filter_owned(v: Vec<i32>, min: i32) -> Vec<i32>
```

Consomme `v` et retourne un nouveau `Vec<i32>` contenant les éléments `>=
min`, dans leur ordre d'origine.

### Exercice 6 — `sort_in_place`

```rust
pub fn sort_in_place(v: &mut [i32])
```

Trie `v` par ordre croissant **en place**, sans allocation (un `&mut [i32]`
accepte aussi `&mut Vec<i32>` par coercion).

### Exercice 7 — `clone_and_consume`

```rust
pub fn clone_and_consume(s: &str) -> (String, usize)
```

Construit une `String` possédée à partir de l'emprunt `s`, puis retourne
`(copie, longueur)` où `copie` est un clone indépendant et `longueur ==
s.chars().count()`.

Les tests d'intégration (`tests/exercises.rs`) contiennent des scénarios
`move` / `clone` / emprunt imbriqués pour vérifier que les appels successifs
respectent bien le modèle de propriété.

## 12. Vérifier le chapitre

Depuis `chapitre-05-ownership-et-borrowing` :

```powershell
.\verify.ps1
```
