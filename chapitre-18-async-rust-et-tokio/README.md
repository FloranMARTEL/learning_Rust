# Chapitre 18 — Async Rust & Tokio

L'asynchrone permet à **une seule thread** de faire progresser des milliers
d'opérations d'E/S simultanées : quand une tâche attend un réseau, un fichier
ou un timer, elle *rend la main* au runtime au lieu de bloquer le thread.
C'est le modèle de `async`/`await` Rust, de `Promise`/`async` JS, des coroutines
Kotlin et de `asyncio` Python — mais avec une représentation **sans allocation**
et sans garbage collector.

> À ne pas confondre avec les threads du chapitre 17 : Go utilise des goroutines
> préemptives (plusieurs threads OS avec work-stealing) et l'appel bloquant
> `time.Sleep` est suspendu par le runtime Go de façon transparente. En Rust,
> l'async est **coopératif** : une tâche ne cède que sur un `.await`.

## 1. `async fn` et le trait `Future`

```rust
pub async fn delayed_value(ms: u64, value: u32) -> u32 {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
    value
}
```

Une `async fn` ne s'exécute **pas** quand on l'appelle : elle retourne une
valeur qui implémente `std::future::Future<Output = u32>`. Rien ne se passe
tant qu'on ne la « poll » pas (via `.await` ou un runtime).

Le trait `Future` a une seule méthode :

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Le runtime appelle `poll` ; si la ressource n'est pas prête, la tâche retourne
`Poll::Pending` et enregistre un **waker** qui réveillera la tâche quand elle
sera prête. `Pin` garantit que le futur ne sera pas déplacé en mémoire après
avoir été pollé (les états internes peuvent contenir des auto-références).
En code applicatif, on n'a presque jamais à manipuler `Pin` directement.

## 2. Le runtime Tokio et `#[tokio::main]`

La bibliothèque standard ne fournit **aucun runtime async** : elle définit
uniquement `Future`. Tokio est le runtime le plus utilisé (réseau, timers,
tâches, canaux, fichiers).

```toml
tokio = { version = "1", features = ["full"] }
```

```rust
#[tokio::main]
async fn main() {
    println!("{}", delayed_value(10, 42).await);
}
```

`#[tokio::main]` transforme `main` en une fonction synchrone qui construit un
runtime multi-thread et bloque sur le futur principal. Dans les tests,
`#[tokio::test]` fait la même chose pour chaque test.

## 3. `tokio::spawn` et `JoinHandle`

```rust
let handle = tokio::spawn(async move { 40 + 2 });
let value = handle.await.unwrap();
```

Contrairement à `std::thread::spawn`, `tokio::spawn` lance une **tâche** sur le
runtime (légère, sans thread OS dédié). Elle retourne un `JoinHandle<T>` qui
est lui-même un `Future<Output = Result<T, JoinError>>`.

Deux obligations :

- `'static` : la tâche ne peut pas emprunter une variable locale ; utiliser
  `move` et `Arc` pour partager ;
- `Send` : le runtime multi-thread peut déplacer la tâche d'un worker à un
  autre. Un `Rc<RefCell<T>>` ou un `MutexGuard` vivant à travers un `.await`
  rend le futur `!Send` et refuse de compiler.

Pour lancer plusieurs tâches et récupérer leurs résultats dans l'ordre de
lancement, on collecte les `JoinHandle` puis on les `.await` dans cet ordre :
les tâches s'exécutent **en parallèle**, mais la collecte respecte l'ordre.

## 4. `sleep`, `timeout` et `select!`

```rust
use std::time::Duration;

tokio::time::sleep(Duration::from_millis(50)).await;
let maybe = tokio::time::timeout(Duration::from_millis(10), fut).await.ok();
```

- `sleep` est **non bloquant** : il rend la main au runtime, contrairement à
  `std::thread::sleep`.
- `timeout` retourne `Result<T, Elapsed>` ; `.ok()` donne `Option<T>`.
- `tokio::select!` attend plusieurs branches en parallèle et exécute la
  première qui se termine :

```rust
tokio::select! {
    v = fut_a => println!("A: {v}"),
    v = fut_b => println!("B: {v}"),
}
```

Utile pour implémenter une course, un délai maximal ou l'annulation d'une
tâche (quand on `drop` un futur, il est annulé proprement).

## 5. Canaux `tokio::sync::mpsc` et `JoinSet`

`tokio::sync::mpsc::channel(capacity)` crée un canal asynchrone à capacité
bornée (`tx.send(...).await` attend si le canal est plein, `rx.recv().await`
retourne `Option<T>`, `None` quand tous les `Sender` sont droppés). C'est le
pendant des canaux Go, avec **backpressure** explicite.

`tokio::task::JoinSet` permet de spawn un ensemble de tâches et de récupérer
les résultats au fur et à mesure (`join_next().await`) ou de toutes les
annuler au `drop`.

> Piège : `std::sync::mpsc::Receiver::recv()` **bloque le thread** ; dans un
> runtime async, utiliser `tokio::sync::mpsc`.

## 6. Pièges classiques (et les plus coûteux)

1. **`std::thread::sleep` dans une tâche async** : bloque le worker du runtime ;
   utiliser `tokio::time::sleep`.
2. **Garder `std::sync::MutexGuard` à travers un `.await`** : le futur devient
   `!Send` (refus de `spawn`) et risque de bloquer tout le runtime ; utiliser
   `tokio::sync::Mutex` et faire `drop(guard)` avant l'`.await`.
3. **Calcul CPU long sans yield** : l'async est coopératif ; une boucle CPU
   starve les autres tâches (`tokio::task::yield_now()` ou `spawn_blocking`).
4. **Oublier `.await`** : l'appel à une `async fn` crée un futur inerte ; le
   compilateur émet `unused_must_use`, mais le bug passe parfois inaperçu.
5. **Emprunter une variable locale dans `tokio::spawn`** : exiger `'static` ;
   cloner un `Arc` avant la closure `move`.
6. **Confondre `std::sync::mpsc` et `tokio::sync::mpsc`** : le premier bloque le
   thread du runtime.

## 7. Analogies récapitulatives

| Langage | Modèle | Point commun / différence |
|---|---|---|
| Go | goroutines + canaux, scheduler préemptif | `tokio::spawn` ≈ `go`, `mpsc` ≈ `chan`, mais `.await` explicite |
| JS / TS | `Promise` + event loop mono-thread | `Future` ≈ `Promise`, `.await` identique ; Rust est `Send` vérifié et sans GC |
| Kotlin | coroutines + `suspend` + `Job` | `async fn` ≈ `suspend fun`, `JoinHandle` ≈ `Deferred`, `select!` ≈ `select` |
| Python | `asyncio` + `await` + `create_task` | `tokio::spawn` ≈ `create_task`, mais pas de dynamic typing ni de GC |

## 8. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfait
le contrat. Dépendance : `tokio = { version = "1", features = ["full"] }`.
Les tests utilisent `#[tokio::test]`.

### Exercice 1 — `delayed_value`

```rust
pub async fn delayed_value(ms: u64, value: u32) -> u32
```

`tokio::time::sleep(Duration::from_millis(ms)).await` puis retourne `value`.

### Exercice 2 — `fetch_all`

```rust
pub async fn fetch_all(values: Vec<u32>) -> Vec<u32>
```

Lance `tokio::spawn(delayed_value(10, v))` pour chaque élément et retourne les
résultats **dans l'ordre d'entrée** ; `values` vide -> vecteur vide.

### Exercice 3 — `race_or_timeout`

```rust
pub async fn race_or_timeout(ms: u64, value: u32) -> Option<u32>
```

`tokio::time::timeout(Duration::from_millis(ms), delayed_value(50, value)).await.ok()`
: `Some(value)` si le délai est suffisant, `None` si timeout.

### Exercice 4 — `channel_pipeline`

```rust
pub async fn channel_pipeline(inputs: Vec<u32>) -> Vec<u32>
```

Envoie les `inputs` dans un canal `tokio::sync::mpsc`, un consumer spawné
calcule `v * 2`, retourne les résultats **dans l'ordre** ; entrée vide ->
vecteur vide.

## 9. Vérification

Depuis `chapitre-18-async-rust-et-tokio` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
