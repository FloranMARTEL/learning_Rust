# Chapitre 15 — Smart pointers & interior mutabilité

En Rust, la mémoire est gérée sans garbage collector et sans `delete` : la
règle d'ownership (chapitre 5) suffit dans la grande majorité des cas. Mais
certains besoins sortent du cadre d'une propriété unique et d'un emprunt
statiquement vérifié : un arbre récursif, une valeur partagée entre plusieurs
possesseurs, un cache modifiable via une référence `&self`, ou une donnée
accessible depuis plusieurs threads.

Les **smart pointers** répondent à ces besoins. Ce sont des structs qui
possèdent une valeur et implémentent `Deref` (et souvent `Drop`), ajoutant des
garanties ou des sémantiques particulières.

## 1. `Box<T>` : allocation sur le tas

`Box<T>` possède exactement une valeur `T` allouée sur le tas (*heap*). C'est
l'équivalent de `std::unique_ptr<T>` en C++, avec une différence majeure : le
compilateur garantit qu'il n'existe **jamais** qu'un seul propriétaire, pas de
`release()`, pas de double `free`, et `drop` est appelé automatiquement.

Son usage principal est la **récursivité** : une struct ne peut pas contenir
une valeur de sa propre taille, car la taille serait infinie.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub value: i32,
    pub children: Vec<Node>,
}
```

Ici `Vec<Node>` contient déjà une indirection (le tas), donc la taille de
`Node` est finie. Sans le `Vec`, il faudrait écrire `children: Vec<Box<Node>>`
ou `next: Option<Box<Node>>` pour une liste chaînée.

> En Go / Java / Python / JS, tous les objets sont implicitement derrière un
> pointeur : on ne pense pas à la taille des structs. En C++, on écrit
> `std::vector<Node>` (qui stocke les `Node` par valeur, mais le vecteur lui-même
> alloue sur le tas). En Rust, `Vec<Node>` fonctionne de la même façon : seul le
> type récursif *direct* (`struct A { a: A }`) est interdit.

`Box<T>` implémente `Deref<Target = T>` : `*boxed` accède à la valeur, et la
*deref coercion* permet de passer `&Box<String>` là où `&str` est attendu.
L'opération `Box::new(v)` déplace `v` vers le tas ; `String`, `Vec<T>` et
`Box<T>` ont déjà un coût d'allocation, donc les imprimer ensemble est naturel.

## 2. `Rc<T>` : comptage de références mono-thread

`Rc<T>` (*Reference counted*) permet à plusieurs variables de **partager la
propriété** d'une même valeur, avec un compteur incrémenté à chaque `clone()`
et décrémenté à chaque `drop`. Quand le compteur tombe à zéro, la valeur est
libérée.

C'est l'équivalent de `std::shared_ptr<T>` en C++, mais **uniquement pour un
seul thread** : le compteur n'est pas atomique (plus rapide). `Rc<T>` n'est ni
`Send` ni `Sync`, donc le compilateur refuse de l'envoyer à `thread::spawn`.

```rust
use std::rc::Rc;
let a = Rc::new(String::from("partagé"));
let b = Rc::clone(&a); // n'effectue pas de copie profonde de la String
```

> Analogies : `shared_ptr` C++ pour la sémantique, mais sans cycle de vie manuel
> ni `weak_ptr` oublié ; contrairement au GC de Go / Java / Kotlin / Python, la
> libération est **déterministe** (au dernier `drop`), sans pause de collection.

### Le piège des cycles

Deux `Rc` qui se référencent mutuellement gardent le compteur > 0 pour
toujours : la mémoire fuite. On casse le cycle avec `Weak<T>` : une référence
**non possédante** qui ne compte pas dans le compteur fort. On la convertit en
`Option<Rc<T>>` via `weak.upgrade()` quand on a besoin de la valeur, et on
stockera typiquement le parent d'un nœud en `Weak` (les enfants restant en
`Rc`).

## 3. `Cell<T>` et `RefCell<T>` : interior mutabilité

Normalement, `&T` est immuable : c'est la base du borrowing. L'
**interior mutabilité** assouplit cette règle pour un type qui * choisit * de
vérifier les emprunts autrement.

- `Cell<T>` : mutabilité par **copie** (`get`, `set`, `replace`). Pas d'emprunt
  possible vers l'intérieur, donc pas de risque de référence pendante. Pour
  `Copy` (ou des types comme `String` avec `take`/`replace`).
- `RefCell<T>` : emprunts **vérifiés à l'exécution** via `borrow()` (`Ref<T>`)
  et `borrow_mut()` (`RefMut<T>`). Le compilateur accepte `&self` ; à
  l'exécution, deux emprunts mutables simultanés ou un emprunt mutable pendant
  un emprunt immuable déclenchent un `panic!` au lieu d'une erreur de
  compilation.

```rust
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct Cache {
    inner: Rc<RefCell<HashMap<String, String>>>,
}
```

C'est le motif classique « `Rc<RefCell<T>>` » : partage de propriété +
mutation via une référence partagée. On le retrouve dans les systèmes de
graphes et certaines interfaces à base de callbacks.

> Piège : `RefCell` ne rend pas le code « plus sûr », il **déplace** la
> vérification de la compilation vers l'exécution. Gardez les emprunts `Ref` /
> `RefMut` courts (ne pas les garder à travers un appel récursif ou un `await`).
>
> Comparaison : Java / Go / Python autorisent la mutation via une référence
> partagée sans distinction `&` / `&mut` ; Rust fait ce choix **par type**
> (`RefCell`) et paye un petit contrôle de compteur à l'exécution.

## 4. Aperçu multi-thread : `Arc`, `Mutex`, `RwLock`

Quand le partage traverse les threads :

| Type | Rôle | Équivalent |
|---|---|---|
| `Arc<T>` | `Rc<T>` avec compteur **atomique** (`Send + Sync` si `T` l'est) | `std::shared_ptr` thread-safe |
| `Mutex<T>` | exclusion mutuelle ; `lock()` retourne un `LockResult<MutexGuard<T>>` | `std::mutex` C++, `synchronized` Java |
| `RwLock<T>` | plusieurs lecteurs **ou** un seul écrivain | `std::shared_mutex` C++, `sync.RWMutex` Go |

`Arc<Mutex<T>>` est le pendants multi-thread de `Rc<RefCell<T>>`. Un `Mutex`
peut empoisonner (*poisoning*) si un thread panique pendant qu'il le détient :
`lock()` retourne alors `Err(PoisonError<...>)`, qu'on peut ignorer avec
`.unwrap()` ou `.unwrap_or_else(|e| e.into_inner())`. Détail crucial : le
`MutexGuard` est libéré à la fin de sa portée — **jamais** ne le garder vivant
à travers un `.await` en async (chapitre 18).

> Un `Mutex<T>` peut souvent être évité : `Arc<Vec<T>>` en lecture seule, ou
> des canaux (`mpsc`), ou des atomiques pour un simple compteur sont plus
> simples et plus rapides.

## 5. `Cow<'a, str>` : emprunter ou posséder selon le besoin

`Cow<'a, B>` (*Clone on Write*) est une énumération à deux variantes :

```rust
pub enum Cow<'a, B> {
    Borrowed(&'a B),
    Owned(<B as ToOwned>::Owned),
}
```

Pour `Cow<'_, str>`, `Borrowed(&str)` ne fait **aucune allocation** quand la
chaîne est déjà conforme, et `Owned(String)` alloue seulement quand une
 transformation est nécessaire (trim, mise en majuscule, échappement…).

C'est très courant dans les API de normalisation : le cas « déjà propre » reste
gratuit. `Cow` implémente `Deref<Target = str>`, donc `.as_ref()` ou les
méthodes de `str` fonctionnent dans les deux cas.

Attention à l'Unicode : `to_uppercase()` / `to_lowercase()` travaillent sur des
`char` (points de code), pas sur des octets, et peuvent changer le nombre
d'octets (ex. `ß` -> `SS`). Pour une « première lettre en majuscule », on
découpe avec `chars().next()` puis `to_uppercase()`, et on conserve le reste
tel quel.

## 6. `Drop` : nettoyage déterministe

Tout type implémentant `Drop` voit `fn drop(&mut self)` appelé automatiquement
quand la valeur sort de portée, dans l'ordre inverse de création. C'est le
RAII de C++ (`std::unique_ptr`, `std::lock_guard`), sans `delete` ni
`finally` à écrire.

- On ne peut **pas** appeler `x.drop()` soi-même : utiliser `std::mem::drop(x)`.
- Un type avec `Drop` ne peut pas être `Copy`.
- On ne peut pas déplacer un champ hors de `self` dans une méthode qui consomne
  `self` (le compilateur s'assure que `drop` pourra toujours s'exécuter).

`Box`, `Vec`, `String`, `MutexGuard`, `Ref` implémentent tous `Drop` : c'est
ce qui libère la mémoire, les verrous et les emprunts à la sortie de portée.

## 7. Smart pointers et modèles de mémoire des autres langages

| Langage | Modèle | Conséquence en Rust |
|---|---|---|
| C | `malloc`/`free` manuels | `Box<T>` + `Drop` : propriété unique, libération automatique |
| C++ | `unique_ptr` / `shared_ptr` / `weak_ptr` | `Box` / `Rc` (ou `Arc`) / `Weak`, avec vérification d'aliasing par le compilateur |
| Go | GC + pointeurs, `sync.Mutex` | Pas de GC ; `Rc`/`Arc` comptent les références, libération déterministe |
| Java / Kotlin / Python / JS | GC, toutes les références sont partageables | `&T` vs `&mut T` par défaut ; `Rc<RefCell<T>>` si l'on veut du partage mutable |

Le choix n'est pas « quel smart pointer utiliser partout », mais **le moins
contraint qui suffit** : valeur sur la pile > `Box` > `Rc<RefCell<T>>` >
`Arc<Mutex<T>>`. Chaque couche ajoute une indirection et/ou un contrôle à
l'exécution.

## 8. Pièges classiques

1. **Cycle `Rc`** : deux nœuds qui pointent l'un vers l'autre avec `Rc` ne sont
   jamais libérés ; utiliser `Weak` pour le lien « vers le parent ».
2. **`Rc` envoyé à un thread** : refus de compilation (`Rc<T>: !Send`) ; passer
   à `Arc<T>`.
3. **`RefCell::borrow_mut` deux fois** : `panic!` à l'exécution ; réduire la
   durée de vie du `RefMut` (portée interne, `drop` explicite).
4. **Confondre `Rc::clone(&x)` et `x.clone()`** : sur `Rc<RefCell<T>>`,
   `x.clone()` clone le `Rc` (partage), mais sur `RefCell<T>` seul, `.clone()`
   clone le contenu. Préférer `Rc::clone(&x)` pour rendre l'intention visible.
5. **`Cow::Borrowed` modifié sans faire attention** : `to_mut()` force la
   conversion en `Owned` et alloue.
6. **Indexer des caractères Unicode comme des octets** : `s[..1]` coupe un
   `char` multi-octets et panique ; utiliser `chars()`.

## 9. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfy
le contrat. Std uniquement, aucune dépendance externe.

### Exercice 1 — `node_sum`

```rust
pub fn node_sum(node: &Node) -> i32
```

Somme récursive des `value` : `node.value` plus la somme des `node_sum`
appliqués à chaque enfant. Feuille -> `node.value`.

### Exercice 2 — `boxed_reverse`

```rust
pub fn boxed_reverse(s: String) -> Box<String>
```

Inverse l'ordre des **caractères Unicode** (`char`), pas des octets, et
retourne le résultat dans un `Box<String>`. Chaîne vide -> `Box::new(String::new())`.

### Exercice 3 — `Cache::new`

```rust
pub fn new() -> Self
```

Crée un `Cache` vide. Les clones partagent le même `Rc<RefCell<HashMap<...>>>`.

### Exercice 4 — `Cache::insert`

```rust
pub fn insert(&self, key: &str, value: &str)
```

Insère ou remplace la valeur associée à `key` (via `borrow_mut()`).

### Exercice 5 — `Cache::get`

```rust
pub fn get(&self, key: &str) -> Option<String>
```

Retourne une **copie** de la valeur (`String`) si la clé existe, `None`
sinon. Ne pas retourner de référence vers l'intérieur du `RefCell`.

### Exercice 6 — `Cache::len` et `Cache::is_empty`

```rust
pub fn len(&self) -> usize
pub fn is_empty(&self) -> bool
```

Nombre d'entrées, et `true` si le cache est vide.

### Exercice 7 — `cow_normalize`

```rust
pub fn cow_normalize(s: &str) -> Cow<'_, str>
```

- Si `s` n'est pas vide, commence par une majuscule Unicode et n'a ni espace
  de début ni espace de fin : retourner `Cow::Borrowed(s)` (aucune allocation).
- Sinon : retourner `Cow::Owned` composé de `s.trim()` avec la première lettre
  Unicode mise en majuscule, le reste inchangé.
- Chaîne vide ou composée uniquement d'espaces : `Cow::Owned(String::new())`.

## 10. Vérification

Depuis `chapitre-15-smart-pointers` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
