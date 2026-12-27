# Chapitre 8 — Collections & itérateurs

Jusqu'ici nous avons manipulé des valeurs isolées et des slices. Il faut
maintenant stocker des quantités variables d'éléments, associer des clés à des
valeurs, et **traiter des suites de données** de façon idiomatique. C'est le
chapitre où l'on passe d'un style impératif (`for i in 0..len`) au style
fonctionnel à la Rust : itérateurs paresseux et chaînes d'adaptateurs.

## 1. `Vec<T>` : tableau redimensionnable sur le tas

```rust
let mut v: Vec<i32> = Vec::new();
v.push(10);
v.push(20);
let n = v.len();
let troisieme = v.get(2); // Option<&i32> : aucune panique
```

Un `Vec` possède trois champs sur la pile : un pointeur vers le tas, `len`
(nombre d'éléments initialisés) et `cap` (capacité allouée). Quand `len == cap`,
`push` réalloue et **déplace** tous les éléments vers un nouveau bloc : c'est
pourquoi un emprunt vers un élément interdit un `push` (règles du chapitre 5).

| Opération | Complexité | Note |
|---|---|---|
| `push` / `pop` | amorti O(1) | réallocation occasionnelle |
| `v[i]` | O(1) | **panique** si hors bornes |
| `v.get(i)` | O(1) | `Option<&T>` / `Option<&mut T>` |
| `insert` / `remove` | O(n) | décalage des éléments |
| `sort` / `sort_unstable` | O(n log n) | `sort_unstable` n'alloue pas (cf. `sort_in_place`) |
| `iter` / `iter_mut` / `into_iter` | O(1) à la création | paresseux |

Équivalents : `std::vector<T>` en C++, `[]T` (append) en Go, `ArrayList<T>` en
Java/Kotlin, `list` en Python, `Array` en JS/PHP.

> `&Vec<T>` se convertit automatiquement en `&[T]` (*deref coercion*) : une
> fonction qui prend `&[T]` accepte `&vec`, un tableau `[T; N]` ou une slice
> `&vec[1..3]`. Préférer `&[T]` comme paramètre : plus général.

## 2. `String` vs `&str` et UTF-8

Une `String` est un `Vec<u8>` **garanti UTF-8 valide** ; `&str` en est une vue
empruntée. En Rust, `s.len()` renvoie un nombre d'**octets**, pas de
caractères :

```rust
assert_eq!("é".len(), 2);          // 2 octets UTF-8
assert_eq!("é".chars().count(), 1); // 1 caractère Unicode
assert_eq!("🦀".len(), 4);
```

**L'indexation `s[i]` est interdite** : contrairement à Python (`s[0]`),
Java/Kotlin/JS (`s.charAt(0)`, `s[0]`) ou PHP (`$s[0]` = 1 octet), `"é"[0]`
ne compile même pas. Pourquoi ? Parce que le coût d'un accès « par caractère »
n'est pas constant en UTF-8 : il faut parcourir depuis le début. Et `&s[0..1]`
sur `"é"` panique, car l'octet 1 coupe un caractère en plein milieu.

Les outils corrects :

| Besoin | API |
|---|---|
| Itérer sur les caractères | `s.chars()` |
| Itérer sur `(index_octets, char)` | `s.char_indices()` |
| Découper par index d'octets sans paniquer | `s.get(..i)` → `Option<&str>` |
| Vérifier une frontière UTF-8 | `s.is_char_boundary(i)` |
| Itérer sur les octets | `s.as_bytes()` |
| Longueur en caractères | `s.chars().count()` |
| Découper en mots | `s.split_whitespace()` |

`String` impose UTF-8, là où Go `string` est UTF-8 par convention (mais peut
contenir des octets arbitraires), C++ `std::string` et PHP sont des suites
d'octets, et Java/JS/Python utilisent UTF-16 ou des code points. C'est pour
cela que la normalisation (`to_lowercase`, `trim_matches`, `chars`) est
explicite en Rust.

## 3. `HashMap<K, V>` et `HashSet<T>`

```rust
use std::collections::{HashMap, HashSet};

let mut scores = HashMap::new();
scores.insert("Ada", 10);
let v = scores.get("Ada").copied().unwrap_or(0);
scores.entry("Bob").or_insert(0);

let mut vu = HashSet::new();
vu.insert(42);
```

- Le **hashing impose `K: Eq + Hash`** ; le compilateur le vérifie (pas de clé
  non hashable, contrairement à un `dict` Python qui lève à l'exécution).
- Par défaut, Rust utilise SipHash 1-3 (résistant aux collisions malveillantes),
  contrairement aux hashers plus rapides mais non sécurisés de C++/Go/Java.
- L'ordre d'itération d'un `HashMap` / `HashSet` est **non déterministe** et
  change à chaque exécution (graine aléatoire). Ne jamais en déduire un ordre
  de sortie : trier avant d'afficher ou de retourner un `Vec`.
- `entry(k).or_insert(v)` évite un double lookup ; `or_default()` initialise à
  la valeur par défaut.

Équivalents : `map[string]int` (Go), `unordered_map` (C++), `HashMap` (Java),
`dict` (Python), `Map` / `Object` (JS), tableaux associatifs (PHP).

## 4. `VecDeque<T>` et `BTreeMap<K, V>`

La bibliothèque standard propose aussi :

- `VecDeque<T>` : file à double extrémité (`push_front`, `push_back`,
  `pop_front`, `pop_back`) en O(1) amorti, implémentée par un tampon circulaire.
  Équivalent de `std::deque` (C++) / `collections.deque` (Python), absent tel
  quel en Go (on utilise une liste chaînée ou un slice avec décalage).
- `BTreeMap<K, V>` / `BTreeSet<T>` : arbre B ordonné ; les clés sont triées et
  l'itération est **déterministe** (`K: Ord`). O(log n) par opération, plus
  lent qu'un `HashMap` en moyenne, mais permet `range(..)`, `first_key_value`,
  etc. Équivalent de `std::map` (C++) / `TreeMap` (Java).

| Collection | Accès | Ordre | Complexité moyenne |
|---|---|---|---|
| `Vec<T>` | index O(1) | insertion | `push` O(1) amorti |
| `VecDeque<T>` | extrémités O(1) | insertion | `push_front/back` O(1) amorti |
| `HashMap<K,V>` | clé | arbitraire | O(1) |
| `BTreeMap<K,V>` | clé | trié (`Ord`) | O(log n) |

## 5. Itérateurs paresseux

Un itérateur est une valeur qui produit une suite d'éléments à la demande via
`Iterator::next(&mut self) -> Option<Self::Item>`. **Rien n'est calculé avant
la consommation** : c'est la paresse (_laziness_).

```rust
let somme: i64 = (1..=100)
    .filter(|x| x % 2 == 0)
    .map(|x| x * x)
    .sum();
```

Adaptateurs courants :

| Adaptateur | Rôle |
|---|---|
| `map(f)` | transforme chaque élément |
| `filter(p)` | ne garde que les éléments vérifiant `p` |
| `filter_map(f)` | `f` retourne `Option`, les `None` sont ignorés |
| `take(n)` / `skip(n)` | limite / saute les premiers éléments |
| `zip(other)` | associe deux itérateurs en tuples |
| `enumerate()` | ajoute l'index `(i, item)` |
| `flat_map(f)` | aplatit les itérateurs produits |
| `fold(init, f)` | réduit la suite en une seule valeur |
| `sum()` / `count()` / `collect()` | consomme l'itérateur |

`collect()` convertit la suite en collection (`Vec`, `HashMap`, `BTreeSet`,
`String`…) : le type cible est déduit de l'annotation ou du contexte, par
exemple `let v: Vec<i32> = ...collect();`.

> Analogie : les générateurs Python, les streams Java/Kotlin, les pipelines
> `|>` en JS ou les channels Go — mais sans allocation intermédiaire et avec
> vérification complète à la compilation. Le compilateur fusionne souvent les
> adaptateurs en une seule boucle machine (« zero-cost abstraction »).

## 6. `iter`, `iter_mut`, `into_iter`

Trois façons de parcourir une collection, qui correspondent directement aux
règles d'ownership du chapitre 5 :

| Méthode | Élément produit | Possession | Usage |
|---|---|---|---|
| `v.iter()` | `&T` | emprunt partagé | lecture, collection réutilisable |
| `v.iter_mut()` | `&mut T` | emprunt exclusif | modification en place |
| `v.into_iter()` | `T` | **consomme** `v` | transférer / déplacer les valeurs |

Et dans un `for` : `for x in &v` = `iter()`, `for x in &mut v` = `iter_mut()`,
`for x in v` = `into_iter()` (la variable `v` n'est plus utilisable ensuite).
C'est une différence nette avec Go (`for _, x := range v` copie ou partage
selon le type) et C++ (`for (auto& x : v)` vs `for (auto x : v)`).

## 7. Écrire son propre itérateur

Implémenter `Iterator` ne demande qu'une méthode, `next` :

```rust
struct Compteur { actuel: u32 }

impl Iterator for Compteur {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        // ... retourner Some(valeur) puis mettre à jour l'état, ou None
    }
}
```

- `type Item = ...` est un **type associé** : il définit le type produit.
- `Some(x)` = un élément de plus ; `None` = fin de l'itération (l'itérateur
  peut rester « fusionné » et continuer à retourner `None`).
- Une fois `Iterator` implémenté, tous les adaptateurs (`.map`, `.take`,
  `.collect`, `for ... in ...`, `.sum`) deviennent automatiquement disponibles.
- Attention à ne pas décrémenter un entier non signé en dessous de zéro :
  pour un décompte jusqu'à `0` inclus, décrémenter **après** avoir produit la
  valeur, et retourner `None` dès que l'état est négatif (d'où un `i32` pour
  `Countdown`).

## 8. Pièges classiques

1. **Indexer une `&str`** : `s[0]` ne compile pas ; utiliser `chars()` ou
   `char_indices()`.
2. **Supposer un ordre sur `HashMap`** : trier explicitement avant de
   retourner un `Vec` (cf. `top_words`).
3. **Oublier `mut` sur la variable itérée avec `iter_mut()`** : erreur du
   borrow checker.
4. **Utiliser `v` après `for x in v`** : `v` a été consommé (`into_iter`) ;
   employer `for x in &v` si besoin de le réutiliser.
5. **Débordement d'un compte à rebours `u32`** : `0 - 1` panique en debug ;
   tester avant de décrémenter ou utiliser un type signé pour l'état.
6. **Confondre `sort` et `sort_unstable`** : `sort` est stable (conserve
   l'ordre des éléments égaux) mais peut allouer ; `sort_unstable` trie en
   place sans allocation.
7. **Oublier de normaliser avant de compter** : `"Rust"` et `"rust"` sont deux
   clés distinctes dans un `HashMap<String, usize>`.

## 9. Exercices

Implémentez chaque fonction et l'itérateur dans `src/lib.rs` en remplaçant
`todo!()`. Std uniquement.

### Exercice 1 — `word_frequencies`

```rust
pub fn word_frequencies(text: &str) -> HashMap<String, usize>
```

Découper avec `split_whitespace`, passer chaque mot en minuscules
(`to_lowercase`), puis le nettoyer avec
`trim_matches(|c: char| !c.is_alphanumeric())`. Ignorer les mots vides après
normalisation. Compter les occurrences par mot normalisé.

### Exercice 2 — `top_words`

```rust
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)>
```

Mêmes fréquences que `word_frequencies`, puis tri par fréquence
**décroissante** et, en cas d'égalité, par mot **alphabétique croissant** ;
retourner les `n` premiers couples. `n == 0` → vecteur vide ; `n` supérieur au
nombre de mots distincts → tous les mots.

### Exercice 3 — `unique_preserve_order`

```rust
pub fn unique_preserve_order(v: &[i32]) -> Vec<i32>
```

Dédoublonner en conservant la **première** occurrence de chaque valeur, dans
l'ordre du premier index. Ne pas modifier `v`.

### Exercice 4 — `sum_of_squares`

```rust
pub fn sum_of_squares(v: &[i64]) -> i64
```

Somme des carrés des éléments ; `0` pour une slice vide.

### Exercice 5 — `Countdown`

```rust
pub struct Countdown {
    pub current: i32,
}

impl Countdown {
    pub fn new(start: i32) -> Self
}

impl Iterator for Countdown {
    type Item = i32;
    fn next(&mut self) -> Option<i32>
}
```

Décompte depuis `start` jusqu'à `0` **inclus**, puis `None` de façon durable.
Si `start < 0`, `next` retourne immédiatement `None`. Le champ `current` est
public et reflète l'état courant (mis à jour à chaque `next`). Écrire
l'implémentation **sans** utiliser de collection intermédiaire.

### Exercice 6 — `increments`

```rust
pub fn increments(n: usize) -> Vec<usize>
```

Retourne `[0, 1, ..., n - 1]` en construisant le `Vec` **via un itérateur**
(par exemple `collect()`), sans boucle `for` explicite. `n == 0` → vecteur vide.

## 10. Vérifier le chapitre

Depuis `chapitre-08-collections-et-iterateurs` :

```powershell
.\verify.ps1
```
