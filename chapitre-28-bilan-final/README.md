# Chapitre 28 — Bilan final (Parties 0 à 4)

Vous êtes parti de `let x = 5;` et vous avez construit le squelette d'une API
REST complète avec authentification JWT, Argon2, SQLite, pagination, erreurs
uniformes et tests d'acceptation. Ce dernier chapitre consolide le parcours,
donne une grille d'autonomie et ouvre la suite.

## 1. Synthèse du parcours

| Partie | Chapitres | Ce que vous maîtrisez maintenant |
|---|---|---|
| **0 — Démarrage** | 1–3 | `rustup`, `cargo`, `rustfmt`, `clippy`, compilation, crates |
| **1 — Fondations** | 4–9 | types, `if`/`match`/boucles, **ownership & borrowing**, lifetimes, structs/enums, collections & itérateurs |
| **2 — Abstraction & robustesse** | 10–14 | traits & génériques, `Result`/`Option`/`?`, modules & visibilité, tests, formatage |
| **3 — Idiomes avancés** | 15–20 | `Box`/`Rc`/`Arc`, `RefCell`/`Mutex`, closures, `std::thread`, `Send`/`Sync`, `async`/`Tokio`, `unsafe` & macros |
| **4 — De zéro à l'API REST** | 21–28 | HTTP & `serde`, Axum/Tower/Hyper, SQLx + SQLite, architecture en couches, Argon2 & JWT, tests E2E/CI/Docker, capstone |

Le fil rouge : **le compilateur prouve la sûreté de la mémoire et de la
concurrence sans garbage collector**, et les traits permettent d'abstraire sans
coût d'exécution (monomorphisation).

## 2. Carte mentale textuelle

```
Rust
├── Mémoire
│   ├── Ownership : 1 propriétaire, move, Drop déterministe
│   ├── Borrowing : &T (lecture) / &mut T (écriture exclusive)
│   ├── Lifetimes : 'a relie une référence à la durée de vie de sa source
│   └── Smart pointers : Box (tas) · Rc (mono-thread) · Arc (multi-thread)
│                       RefCell / Cell (interior mutabilité) · Mutex / RwLock
├── Types & abstraction
│   ├── struct / enum / match (exhaustif)
│   ├── Trait : contrat de comportement, generics <T: Trait>, impl Trait
│   └── Erreurs : Option (absence), Result<T, E> (échec), ?, thiserror
├── Concurrence
│   ├── std::thread + Arc<Mutex<T>> + canaux mpsc (CPU / parallélisme)
│   ├── async fn -> Future inerte + .await + Tokio (I/O haute densité)
│   ├── Send = transférable entre threads · Sync = &T partageable
│   └── Règle d'or : jamais de verrou std::sync bloquant à travers .await
└── Application (Partie 4)
    ├── HTTP/JSON : serde Serialize/Deserialize, rename_all, validation, ApiError
    ├── Web : Tokio (runtime) → Hyper (HTTP) → Tower (Service/middleware) → Axum
    │         Router, get/post/patch/delete, extracteurs State/Path/Query/Json
    ├── Data : SQLx pool, requêtes paramétrées .bind(), FromRow, migrations, transactions
    ├── Sécurité : Argon2id (hash salé) · JWT HS256 (sub/role/exp) · Bearer
    └── Qualité : tests oneshot, sqlite::memory:, fmt, clippy -D warnings, CI, Docker
```

## 3. Quand utiliser quoi ?

| Besoin | Outil | Pourquoi / analogie |
|---|---|---|
| Valeur possédée par une seule entité | **Ownership** (`String`, `Vec<T>`) | zéro allocation cachée, `Drop` à la sortie de portée ; équivalent d'un `unique_ptr` C++ sans `delete` |
| Lecture sans prise de propriété | **Borrowing** `&T` / `&mut T` | évite les copies ; le borrow checker remplace les revues de code « qui libère quoi ? » |
| Allouer sur le tas / récursivité | `Box<T>` | taille connue à la compilation ; `Box<Node>` dans une liste chaînée |
| Partager en mono-thread | `Rc<T>` (+ `RefCell<T>`) | compteur atomique inutile ; `!Send` |
| Partager entre handlers / threads | **`Arc<T>`** (+ `Mutex<T>` ou `RwLock<T>`) | `Send + Sync` ; état Axum, config, cache |
| Protéger une donnée mutée par `&self` | `Mutex<T>` / `RwLock<T>` | verrou à l'exécution ; pour l'I/O préférer un pool async |
| Exécuter des tâches I/O massives | **`async` + Tokio** | une poignée de threads servent des milliers de connexions ; équivalent Go/Node |
| Calcul CPU parallèle | `std::thread` / `rayon` | `async` ne rend pas le CPU plus rapide ; utiliser des threads ou `spawn_blocking` |
| Définir un comportement commun | **Trait** | polymorphisme statique (`impl Trait`, `<T: Trait>`) ou dynamique (`dyn Trait`) : interface Go, interface Java sans JVM |
| Erreur attendue et récupérable | `Result<T, E>` + `?` | pas d'exceptions : la signature annonce les échecs |
| Persistance relationnelle | **SQLx** + `.bind()` | requêtes paramétrées, async, typées ; pas d'ORM magique |
| Sérialiser un DTO | **`serde`** | une seule paire de derives pour JSON, TOML, etc. |
| Tester un `Router` sans port | `tower::ServiceExt::oneshot` | déterministe, rapide, parallélisable |

## 4. Checklist finale d'autonomie

Cochez honnêtement chaque point, puis calculez votre score avec
`checklist_score(&answers)` et `readiness(score, total)` :

1. [ ] Je sais expliquer pourquoi `let b = a;` rend `a` inutilisable pour un `String`, et quand utiliser `&a` ou `a.clone()`.
2. [ ] Je peux écrire une fonction qui prend `&str` plutôt que `&String` sans corriger le compilateur à l'aveugle.
3. [ ] Je comprends pourquoi `&mut` est exclusif et comment un lifetime `'a` contraint une référence.
4. [ ] Je sais modéliser un état avec `enum` et le traiter exhaustivement par `match`.
5. [ ] Je maîtrise `Option`, `Result`, `?`, `.map`, `.and_then`, `.unwrap_or_else` et sais quand **ne pas** utiliser `unwrap()`.
6. [ ] Je sais écrire un trait générique et choisir entre `impl Trait` et `dyn Trait`.
7. [ ] Je sais structurer un projet en modules (`mod`, `pub`, `use`, `crate::`) et écrire des tests d'intégration dans `tests/`.
8. [ ] Je choisis correctement entre `Box`, `Rc`, `Arc`, `RefCell` et `Mutex` selon le contexte mono/multi-thread.
9. [ ] Je sais lancer une tâche `tokio::spawn` (contraintes `'static + Send`) et attendre ses `JoinHandle`.
10. [ ] Je ne bloque jamais un worker async avec `std::thread::sleep` ou un `MutexGuard` maintenu sur un `.await`.
11. [ ] Je sais sérialiser/désérialiser un DTO avec `serde`, imposer `camelCase` et valider le sens des champs séparément.
12. [ ] Je sais construire un `Router` Axum avec `State`, `Path`, `Query`, `Json` et renvoyer le bon code HTTP.
13. [ ] Je sais tester un `Router` avec `oneshot` et une base `sqlite::memory:` sans serveur externe.
14. [ ] Je sais écrire une requête SQL paramétrée avec SQLx et mapper une ligne via `FromRow`.
15. [ ] Je sépare `routes / service / repo / model / error` et renvoie une erreur JSON uniforme.
16. [ ] Je sais hacher un mot de passe avec Argon2, signer/vérifier un JWT HS256 et protéger une route via un extracteur Bearer.
17. [ ] Je fais tourner `cargo fmt --check` et `cargo clippy --all-targets -- -D warnings` avant chaque livraison.
18. [ ] Je sais lire un log `RUST_LOG`, configurer une CI et construire une image Docker multi-stage.

**Seuils** : `>= 80%` → `"pret"` · `>= 50%` → `"en progression"` · sinon → `"a consolider"` (`total == 0` → `"a consolider"`).

## 5. Quiz final (10 questions, sans corrigé)

Réfléchissez à chaque réponse puis vérifiez-la en relisant le cours ou en
expérimentant dans un chapitre.

1. Pourquoi `fn len(s: &String) -> usize` est-il moins idiomatique que `fn len(s: &str) -> usize` ?
2. Que se passe-t-il à la compilation si l'on garde une référence `&mut v` alors qu'une lecture `&v` existe encore dans la même portée ?
3. Quelle est la différence entre `Box<dyn Error>` et `impl Error` dans la signature d'une fonction ?
4. Pourquoi `Rc<RefCell<T>>` ne peut-il pas être stocké dans l'état partagé d'un serveur Axum ?
5. Une `async fn` effectue-t-elle du travail dès son appel, ou seulement lorsqu'elle est `.await`ie / `spawn`ie ?
6. Pourquoi un `std::sync::MutexGuard` vivant à travers un `.await` pose-t-il problème pour `tokio::spawn` ?
7. Pourquoi `#[serde(rename_all = "camelCase")]` ne suffit-il pas à valider un email ?
8. En Axum 0.8, quelle est la différence entre `/todos/{id}` et `/todos/:id` ? Pourquoi `Json<...>` doit-il être le dernier extracteur ?
9. Pourquoi `sqlite::memory:` impose-t-il `max_connections(1)` sur un pool SQLx, et pourquoi `.bind(title)` protège-t-il contre l'injection SQL ?
10. Un JWT est-il chiffré ? Que garantit sa signature HS256 et que faut-il vérifier en plus de la signature ?

## 6. Pièges fréquents (récapitulatif)

| Piège | Correction |
|---|---|
| `clone()` partout pour « faire marcher le borrow checker » | Emprunter `&T`, ou `Arc` si le partage est réellement nécessaire |
| `unwrap()` sur une entrée utilisateur | `Result` + mapping vers 400/401/404 |
| `std::thread::sleep` dans un handler async | `tokio::time::sleep` (ou `spawn_blocking` pour du CPU) |
| `Rc` dans un état multi-thread | `Arc<Mutex<T>>` ou pool async |
| Oublier `.await` sur un `Future` | Rien ne s'exécute : le compilateur signale un `Future` inutilisé |
| SQL concaténé avec `format!` | `.bind(...)` systématiquement |
| `sqlite::memory:` avec pool multi-connexions | `max_connections(1)` ou base fichier / URI partagée |
| Verrou global `Arc<Mutex<Vec<_>>>` en production | Base de données + pool (SQLx) |
| Secret JWT en dur | Variable d'environnement `JWT_SECRET` + `.env` gitignoré |
| MOT DE PASSE haché avec `sha2` | Argon2id + sel aléatoire (`argon2`) |
| Erreurs au format variable | Une enum `AppError` + un seul `IntoResponse` |
| Tester sur `127.0.0.1:3000` | `ServiceExt::oneshot` ou port éphémère `:0` |

## 7. Mini-exercice de synthèse

Complétez `src/lib.rs` (uniquement `todo!()`) :

### Exercice 1 — `checklist_score`

```rust
pub fn checklist_score(answers: &[bool]) -> (usize, usize)
```

Retourne `(nombre de true, answers.len())` ; `&[]` -> `(0, 0)`.

### Exercice 2 — `readiness`

```rust
pub fn readiness(score: usize, total: usize) -> &'static str
```

- `total == 0` -> `"a consolider"`
- `score * 100 >= total * 80` -> `"pret"`
- `score * 100 >= total * 50` -> `"en progression"`
- sinon -> `"a consolider"`

## 8. Validation globale

Depuis un chapitre :

```powershell
.\verify.ps1
```

Depuis la racine `RustLearning`, pour valider **les 28 chapitres** :

```powershell
.\scripts\verify-all.ps1
```

Ou uniquement la partie 4 :

```powershell
.\scripts\verify-partie-4.ps1
```

## 9. Roadmap après le cours

| Direction | Crates / technologies | Idée de projet |
|---|---|---|
| **RPC & contrats** | `tonic`, `prost`, `gRPC` | Transformer l'API capstone en service gRPC avec intercepteurs JWT |
| **WebAssembly** | `wasm-bindgen`, `wasm-pack`, `yew`, `leptos` | Companion front-end compilé en WASM |
| **CLI** | `clap`, `ratatui`, `anyhow` | Outil en ligne de commande pour administrer les tâches de l'API |
| **Embarqué / temps réel** | `no_std`, `embedded-hal`, `RTIC` | Firmware sur microcontrôleur sans allocateur |
| **Performance** | `criterion`, `tokio-console`, `pprof`, `flamegraph` | Benchmarks, profilage, réduction des allocations |
| **Base & ORM** | `sea-orm`, `diesel`, `sqlx migrate`, PostgreSQL | Passer de SQLite à Postgres avec transactions et pool ajusté |
| **Observabilité** | `tracing`, `opentelemetry`, `prometheus` | Traces distribuées, métriques, dashboards |
| **Réseau avancé** | `quinn` (QUIC), `hyper-util`, `tower-http` | HTTP/3, compression, timeouts, rate limiting |
| **Communauté** | [rust-lang.org](https://www.rust-lang.org), Rustonomicon, `rustc --explain`, crates.io, forums Rust | Lire le code d'Axum/SQLx, ouvrir une PR, corriger un `good first issue` |

Bon voyage en Rust — et souvenez-vous : quand le compilateur refuse votre code,
il vous apprend quelque chose sur la mémoire, le temps ou les types.
