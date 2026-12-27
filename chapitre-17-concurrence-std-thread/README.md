# Chapitre 17 — Concurrence `std::thread`

Rust propose deux modèles de concurrence : les **threads OS** (`std::thread`,
ce chapitre) et l'**async/await** (chapitre 18). Les threads sont préemptifs :
le système d'exploitation les ordonnance, et chaque thread possède sa propre pile.
Le compilateur vérifie statiquement l'absence de data races, même sans verrou
explicite : c'est la promesse « *fearless concurrency* ».

## 1. `thread::spawn` et `JoinHandle`

```rust
use std::thread;

let handle = thread::spawn(|| 40 + 2);
let result = handle.join().unwrap(); // 42
```

`spawn` retourne un `JoinHandle<T>` où `T` est le type de retour de la closure.
`join()` bloque jusqu'à la fin du thread et retourne `Result<T, Box<dyn Any + Send>>`
: `Err` signifie que le thread a paniqué. Si l'on ne `join` pas, le thread
continue en arrière-plan mais ses paniques ne sont plus propagées.

La closure reçoit souvent `move` : `spawn` exige `'static` (la closure ne peut
pas emprunter une variable locale de la pile, dont la durée de vie est plus
courte que celle du thread).

> Comparaison : en Go, `go f()` lance une goroutine (légère, ordonnancée par le
> runtime) et la communication se fait par canaux. En C++, `std::thread` est très
> proche de `thread::spawn`, mais le compilateur ne vérifie pas les data races :
> un `int` partagé sans `std::mutex` est un comportement indéfini. En Java/Kotlin,
> `Thread` / coroutines partagent des objets mutables sans contrôle de compilation.
> En Rust, partager `&mut T` entre threads est **refusé** à la compilation.

## 2. `Send` et `Sync` : les marqueurs de sécurité

Ce sont des **unsafe traits** (marqueurs sans méthode) qui ne se implémentent
pas à la main en code sûr :

| Trait | Signification | Exemples | Contre-exemples |
|---|---|---|---|
| `Send` | la valeur peut être **transférée** à un autre thread | `i32`, `String`, `Vec<T>` si `T: Send` | `Rc<T>` |
| `Sync` | `&T` peut être **partagé** entre threads | `i32`, `Mutex<T>` si `T: Send` | `Cell<T>`, `RefCell<T>` |

`thread::spawn` exige `F: Send + 'static` et `T: Send + 'static`. C'est pourquoi
`Rc<RefCell<T>>` (chapitre 15) ne compile pas avec `spawn` : son compteur n'est
pas atomique et `RefCell` n'est pas synchronisé. On utilise `Arc<Mutex<T>>` à la
place.

## 3. `Arc<Mutex<T>>` et `Arc<RwLock<T>>`

- `Arc<T>` : compteur de références atomique, clonable et `Send + Sync` si
  `T: Send + Sync`.
- `Mutex<T>` : un seul thread détient le verrou à la fois ; `lock()` retourne
  `LockResult<MutexGuard<'_, T>>` qui **déréférence vers `T`** et libère le
  verrou au `drop` du guard (RAII, comme `std::lock_guard` en C++).
- `RwLock<T>` : lecteurs concurrents **ou** un écrivain exclusif ;
  `read()` / `write()`.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0_usize));
let mut handles = vec![];
for _ in 0..4 {
    let c = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        *c.lock().unwrap() += 1;
    }));
}
for h in handles { h.join().unwrap(); }
assert_eq!(*counter.lock().unwrap(), 4);
```

Piège : `counter.lock().unwrap()` garde le verrou jusqu'à la fin de l'instruction
ou de la portée du guard. Ne pas conserver un `MutexGuard` dans une variable
qui vit pendant une longue computation (ni à travers un `.await`, voir chapitre 18).

## 4. Atomics : `AtomicUsize` et `Ordering`

Pour un simple compteur ou un drapeau, un verrou est excessif. Les types
`std::sync::atomic::*` (`AtomicUsize`, `AtomicBool`, `AtomicU64`…) offrent des
opérations **indivisibles** sans mutex :

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

let n = Arc::new(AtomicUsize::new(0));
n.fetch_add(1, Ordering::Relaxed);
```

`Ordering` contrôle la visibilité mémoire :

- `Relaxed` : atomicité seulement, aucune garantie d'ordre avec d'autres
  variables — suffisant pour un compteur indépendant ;
- `Acquire` / `Release` : synchronisation producteur/consommateur ;
- `SeqCst` : ordre global séquentiel, le plus fort (et souvent le plus lent).

> En C/C++ avec `std::atomic<int>`, on retrouve les mêmes `memory_order`.
> En Go, `sync/atomic` offre des opérations similaires ; `Mutex` ou canaux
> restent plus idiomatiques pour la plupart des cas.

## 5. Canaux `mpsc` (multi-producer, single-consumer)

`std::sync::mpsc::channel()` retourne `(Sender<T>, Receiver<T>)`. Plusieurs
`Sender` peuvent être clonés et envoyés à des threads ; le `Receiver` unique
reçoit les messages avec `recv()` (bloquant, `Result<T, RecvError>`) ou `iter()`.

```rust
let (tx, rx) = std::sync::mpsc::channel();
let t = std::thread::spawn(move || tx.send(42).unwrap());
assert_eq!(rx.recv().unwrap(), 42);
t.join().unwrap();
```

Le canal ferme automatiquement quand tous les `Sender` sont détruits : `recv()`
retourne alors `Err(RecvError)`, ce qui permet de terminer proprement une
boucle `for msg in rx`.

**Motif du pool de workers** : un canal de jobs (`Arc<Mutex<Receiver<...>>>`,
chaque worker fait `recv()`) + un canal de retour envoyant `(index, result)`.
On trie ensuite par `index` pour restaurer l'ordre d'entrée des jobs, quel que
soit l'ordre d'achèvement des threads.

## 6. `Barrier`

`std::sync::Barrier::new(n)` synchronise `n` threads : chacun appelle
`wait()`, qui bloque jusqu'à ce que les `n` threads soient arrivés. Utile pour
démarrer un benchmark ou un test de concurrence exactement au même instant.

## 7. Pièges classiques

1. **Oublier `move` sur `spawn`** : « `borrowed value does not live long enough` » ;
   cloner un `Arc` **avant** la closure puis `move`.
2. **Utiliser `Rc` à la place de `Arc`** : erreur `Rc<T> cannot be sent between
   threads safely`.
3. **Oublier `Arc::clone(&x)` et écrire `x.clone()`** : sur `Arc<Mutex<T>>`,
   `x.clone()` clone bien l'`Arc`, mais écrire `Arc::clone` rend l'intention
   explicite et évite de cloner le `T` par erreur sur d'autres types.
4. **Garder un `MutexGuard` trop longtemps** : risque de deadlock (deux verrous
   pris dans des ordres différents) ou de sérialisation inutile.
5. **Compter avec `+= 1` sur un `Arc<Mutex<usize>>` sans verrou** : impossible
   en Rust sûr (bonne nouvelle), mais `fetch_add` est plus simple pour un compteur.
6. **Oublier de `join()`** : le programme principal peut terminer avant les
   threads, ou les paniques passent inaperçues.

## 8. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfait
le contrat. Std uniquement, aucune dépendance externe.

### Exercice 1 — `sum_parallel`

```rust
pub fn sum_parallel(values: Vec<u64>) -> u64
```

Répartit `values` en au plus 4 chunks contigus, lance un thread par chunk,
`join()` et retourne la somme exacte. `values` vide -> `0` ; un seul élément ->
cet élément.

### Exercice 2 — `concurrent_counters`

```rust
pub fn concurrent_counters(threads: usize, increments: usize) -> usize
```

Lance `threads` threads qui incrémentent chacun `increments` fois un compteur
partagé (`Arc<AtomicUsize>` ou `Arc<Mutex<usize>>`), `join()` tous, retourne le
total (`threads * increments`). `threads == 0` ou `increments == 0` -> `0`.

### Exercice 3 — `worker_pool`

```rust
pub fn worker_pool(jobs: Vec<u64>, workers: usize) -> Vec<u64>
```

`workers` threads consomment les jobs depuis un `mpsc` et calculent `job * job`.
Utiliser un canal de retour avec `(index, result)` puis trier par `index` pour
retourner les carrés **dans l'ordre d'entrée des jobs**. `workers == 0` ->
vecteur vide ; `jobs` vide -> vecteur vide.

## 9. Vérification

Depuis `chapitre-17-concurrence-std-thread` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
