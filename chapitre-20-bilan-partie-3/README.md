# Chapitre 20 — Bilan Partie 3

La partie 3 a franchi trois seuils : gérer la mémoire au-delà de l'ownership
unique, structurer des programmes concurrants, et comprendre ce que le
compilateur garantit (ou non) quand on descend au niveau du système.

## 1. Synthèse

### Smart pointers & interior mutabilité (chapitre 15)

| Besoin | Type | Coût | Thread-safe ? |
|---|---|---|---|
| Propriété unique, allocation tas, récursivité | `Box<T>` | 1 allocation | selon `T` (`Send`/`Sync`) |
| Partage mono-thread | `Rc<T>` | compteur non atomique | non (`!Send`) |
| Casser un cycle `Rc` | `Weak<T>` | compteur faible | non |
| Mutation via `&self`, vérification runtime | `Cell<T>` / `RefCell<T>` | néant / compteur | non |
| Partage multi-thread | `Arc<T>` | compteur atomique | oui si `T: Send + Sync` |
| Exclusion mutuelle | `Mutex<T>` / `RwLock<T>` | verrou | oui |
| Éviter une allocation si inchangé | `Cow<'a, str>` | 0 ou 1 allocation | — |
| Nettoyage déterministe | `Drop` | 0 | — |

Règle de choix : **le moins contraint qui suffit** — valeur > `Box` >
`Rc<RefCell<T>>` > `Arc<Mutex<T>>`.

### Closures & itérateurs (chapitre 16)

- Captures : `&T` (`Fn`), `&mut T` (`FnMut`), déplacement / `move` (`FnOnce`).
- `impl Fn` = dispatch statique (monomorphisé) ; `&dyn Fn` = vtable.
- Adaptateurs *lazy* : `map`, `filter_map`, `flat_map`, `fold`, `zip`,
  `enumerate`, `take_while`; consommateurs : `collect`, `sum`, `for`.
- `collect::<Result<Vec<_>, _>>()` transpose `Iterator<Item = Result<T, E>>`
  en `Result<Vec<T>, E>` (court-circuit à la première erreur).

### Threads `std::thread` (chapitre 17)

- `spawn(move || ...)` + `JoinHandle::join()` ; closure `'static + Send`.
- `Send` = transférable entre threads ; `Sync` = `&T` partageable.
- `Arc<Mutex<T>>`, `Arc<RwLock<T>>`, `AtomicUsize` (`Ordering::Relaxed` pour un
  compteur), `mpsc::channel`, `Barrier`.
- Pour conserver l'ordre d'entrée avec un pool : canal de retour `(index, result)`
  puis tri par `index`.

### Async & Tokio (chapitre 18)

- `async fn` retourne un `Future` inerte jusqu'à `.await`.
- `#[tokio::main]` / `#[tokio::test]` construisent le runtime.
- `tokio::spawn` exige `'static + Send` ; collecter les `JoinHandle` **dans
  l'ordre** pour préserver l'ordre des résultats.
- `tokio::time::{sleep, timeout}`, `tokio::select!`, `tokio::sync::mpsc`,
  `JoinSet`.
- **Ne jamais** bloquer un worker avec `std::thread::sleep` ou un
  `std::sync::MutexGuard` gardé à travers un `.await`.

### Bas niveau & macros (chapitre 19, optionnel)

- `unsafe` autorise exactement 5 opérations : pointeurs bruts, fonctions
  `unsafe`, `static mut`, traits `unsafe`, champs de `union`.
- `*const T` / `*mut T`, `ptr.add(i)` en éléments, `#[repr(C)]` pour l'ABI C,
  `#[no_mangle] extern "C"`, `MaybeUninit<T>`.
- Toute fonction `unsafe` documente ses invariants sous `# Safety` ; encapsuler
  le `unsafe` derrière une API sûre et tester les cas limites.
- `macro_rules!` : motifs, `$(...),+`, `$(,)?`, hygiène, `#[macro_export]`.

## 2. Checklist avant de livrer du Rust concurrent / async

- [ ] Aucun `Rc` / `RefCell` traversant une frontière de thread : utiliser `Arc` /
      verrou ou atomique.
- [ ] Tous les `join()` / `.await` de `JoinHandle` sont effectués (paniques
      propagées, ressources libérées).
- [ ] Aucun `std::thread::sleep` ni `std::sync::Mutex::lock` vivant à travers un
      `.await` (et aucun calcul CPU long sans `yield_now` / `spawn_blocking`).
- [ ] Ordre des résultats explicitement préservé (`index` + tri, ou `JoinHandle`
      attendus dans l'ordre) quand le contrat l'exige.
- [ ] Cas limites testés : collection vide, `n == 0`, `workers == 0`, pointeur
      nul, `len == 0`, timeout.
- [ ] Chaque `unsafe` a une section `# Safety` et des tests couvrant ses
      invariants ; chaque struct partagée avec C porte `#[repr(C)]`.
- [ ] `cargo fmt --check` et `cargo clippy --all-targets -- -D warnings` passent.

## 3. Quiz (6 questions, sans corrigé)

Réfléchissez-y à chaud ; les réponses se déduisent des chapitres 15 à 19.

1. Pourquoi `Rc<RefCell<HashMap<String, String>>>` ne peut-il pas être envoyé à
   `std::thread::spawn`, et quels deux types le remplacent en multi-thread ?
2. Une closure qui modifie un `usize` capturé implémente-t-elle `Fn`, `FnMut`
   ou `FnOnce` ? Que se passe-t-il si on ajoute `move` sur une variable `i32` ?
3. Dans `collect::<Result<Vec<i32>, ParseIntError>>()`, que se passe-t-il au
   premier élément invalide : collecte-t-on les éléments suivants, et quel est
   le type retourné ?
4. Pourquoi `Arc<Mutex<T>>` est-il parfois préférable à `Arc<AtomicUsize>`
   malgré le coût du verrou, et inversement ?
5. Dans une tâche `tokio::spawn`, pourquoi un `std::sync::MutexGuard` encore
   vivant au moment d'un `.await` empêche-t-il la compilation ?
6. Sur `#[repr(C)] struct Pair { a: u8, b: u32 }`, pourquoi
   `size_of::<Pair>() == 8` et non `5` ? Que garantit `#[repr(C)]` que
   `#[repr(Rust)]` ne garantit pas ?

## 4. Mini-projet : agrégateur concurrent de batches

Objectif : réunir les acquis de la partie 3 dans un petit service d'agrégation.

- `SharedStore` : `Arc<Mutex<HashMap<String, u64>>>` partageable par clone,
  avec `new()`, `add(&self, key, amount)` (cumul) et `snapshot()` (copie).
- `aggregate_batches` : pour chaque batch, lancer une tâche `tokio::spawn`
  qui reçoit un `Arc<SharedStore>` et ajoute les `(clé, montant)` du batch ;
  attendre toutes les tâches puis retourner la snapshot finale.
- `top_keys` : trier les clés par montant **décroissant**, puis ordre
  alphabétique **croissant** en cas d'égalité, et retourner les `n` premières
  (`n == 0` -> vecteur vide).

Points d'attention : ne pas garder le `MutexGuard` entre deux insertions
inutiles, cloner l'`Arc` avant chaque `move` dans `spawn`, et faire le tri sur
la snapshot (pas sur le `HashMap` verrouillé).

## 5. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfait
le contrat. Dépendance : `tokio = { version = "1", features = ["full"] }`.

### Exercice 1 — `SharedStore::new`

```rust
pub fn new() -> Self
```

Crée un magasin vide. `Default` est déjà dérivé.

### Exercice 2 — `SharedStore::add`

```rust
pub fn add(&self, key: &str, amount: u64)
```

Ajoute `amount` au compteur de `key` (crée l'entrée à 0 si absente).

### Exercice 3 — `SharedStore::snapshot`

```rust
pub fn snapshot(&self) -> HashMap<String, u64>
```

Retourne une copie indépendante de la map courante.

### Exercice 4 — `aggregate_batches`

```rust
pub async fn aggregate_batches(batches: Vec<Vec<(String, u64)>>) -> HashMap<String, u64>
```

Traite chaque batch dans une tâche `tokio::spawn` via `Arc<SharedStore>`,
attend toutes les tâches et retourne la snapshot finale. Entrée vide -> map vide.

### Exercice 5 — `top_keys`

```rust
pub fn top_keys(store: &SharedStore, n: usize) -> Vec<String>
```

Clés triées par valeur décroissante puis ordre alphabétique croissant, `n`
premières ; `n == 0` -> vecteur vide.

## 6. Vérification

Depuis `chapitre-20-bilan-partie-3` :

```powershell
.\verify.ps1
```

Ou, depuis la racine `RustLearning`, pour vérifier les 6 chapitres de la partie 3 :

```powershell
.\scripts\verify-partie-3.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
