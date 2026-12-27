# Chapitre 26 — Tests E2E, CI & déploiement

Écrire une API est une chose ; prouver qu'elle fonctionne à chaque modification
et la livrer en production en est une autre. Ce chapitre cloture la chaîne de
qualité : **stratégie de tests**, **intégration continue (CI)** et **image
Docker multi-stage**.

## 1. Pyramide des tests

```
        / E2E (peu, lents, complets)
       /---------------------------\
      / Intégration (HTTP, DB réelle)\
     /-------------------------------\
    / Unitaires (nombreux, rapides)    \
```

| Niveau | Ce qu'on teste | Vitesse | Exemple ici |
|---|---|---|---|
| Unitaire | Une fonction isolée (`validate_create`, `hash_password`) | µs | `#[test]` |
| Intégration | `Router` + handlers + DB SQLite en mémoire via `oneshot` | ms | `tests/exercises.rs` |
| E2E | Binaire réel, réseau, migrations, front ou client HTTP | s | `curl` / `reqwest` dans une CI dédiée |

Les tests de ce chapitre sont des **tests d'intégration HTTP sans socket** :
`Router` implémente `tower::Service`, donc `ServiceExt::oneshot` exécute le
pipeline complet (routage, extracteurs, sérialisation) en mémoire. Aucun port
à bindings, aucun `sleep` pour attendre le démarrage, aucun test concurrent qui
se marche dessus.

## 2. Fixtures et helpers

Une *fixture* est un état de départ reproductible : une base `sqlite::memory:`
avec migrations, un `AppState` neuf, un utilisateur de test. En Rust, on
factorise ces constructions dans une fonction `async fn setup() -> ...` du
fichier de tests, ou dans `tests/common/mod.rs` (non compilé comme crate de
test autonome).

Ici `body_json(resp)` est le helper fourni dans `src/lib.rs` : il consomme le
body d'une `Response`, lit les octets avec `axum::body::to_bytes` et parse le
JSON. C'est l'équivalent de `resp.json()` (Python requests / JS fetch) ou de
`json.Unmarshal(w.Body.Bytes(), &out)` (Go httptest).

## 3. Intégration continue (GitHub Actions)

Fichier **`/.github/workflows/ci.yml`** (exemple commenté, non exécuté par ce
chapitre) :

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      # 1. Récupère le code
      - uses: actions/checkout@v4

      # 2. Installe la toolchain Rust stable + les composants de qualité
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      # 3. Cache les dépendances compilées (accélère les runs suivants)
      - uses: Swatinem/rust-cache@v2

      # 4. Vérifie le formatage (échoue si 'cargo fmt' serait nécessaire)
      - name: Format
        run: cargo fmt --all -- --check

      # 5. Analyse statique stricte : tous les warnings sont des erreurs
      - name: Clippy
        run: cargo clippy --all-targets -- -D warnings

      # 6. Tests unitaires + intégration (todo!() fait échouer tant que l'exercice est incomplet)
      - name: Tests
        run: cargo test --all-targets
        env:
          RUST_BACKTRACE: 1
```

Points clés :
- `cargo fmt --check` et `clippy -D warnings` tournent **avant** les tests : un
  style propre et zéro warning sont des contrats, pas des suggestions.
- `Swatinem/rust-cache` met en cache `target/` : un build passe de ~3 min à
  ~20 s.
- Sur un projet multi-crates (workspace), ajouter `--workspace`.
- Pour un vrai E2E : démarrer le binaire en `background`, attendre `/health`,
  lancer `reqwest` ou `curl`, puis tuer le processus ; ou utiliser `testcontainers`.

## 4. Déploiement : Dockerfile multi-stage

Fichier **`Dockerfile`** (exemple commenté, non exécuté par ce chapitre) :

```dockerfile
# --- Étape 1 : compilation (image avec l'outil Rust) ---
FROM rust:1.85-bookworm AS builder
WORKDIR /app

# Copie d'abord les manifestes pour profiter du cache Docker des dépendances
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build optimisé en release
RUN cargo build --release

# --- Étape 2 : exécution (image minimale, sans compilateur) ---
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates && rm -rf /var/lib/apt/lists/*

# Utilisateur non-root
RUN useradd --create-home --uid 10001 app
USER app
WORKDIR /app

COPY --from=builder /app/target/release/mon-api ./mon-api
EXPOSE 3000
ENV PORT=3000 \
    RUST_LOG=info

CMD ["./mon-api"]
```

Pourquoi deux étapes ? L'image finale ne contient **ni rustc, ni cargo, ni les
sources** : ~30 Mo au lieu de ~1,5 Go, surface d'attaque réduite. Le
`COPY Cargo.toml Cargo.lock` avant `COPY src` permet de ne recompiler les
dépendances que quand le manifeste change. Pour un binaire totalement statique,
utiliser `FROM scratch` avec `musl` (`x86_64-unknown-linux-musl`).

## 5. Variables d'environnement et logging

```rust
let port: u16 = std::env::var("PORT")
    .unwrap_or_else(|_| "3000".into())
    .parse()
    .expect("PORT invalide");
let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL requis");
let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET requis");
```

- En local : un fichier `.env` (avec `dotenvy`) **gitignoré**, jamais commité.
- En production : secrets injectés par la plateforme (Docker secrets, Kubernetes
  Secrets, Vault, AWS SSM).
- Logging : `tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init();`
  puis `RUST_LOG=info,mon_api=debug` au démarrage. En Axum, la couche
  `tower_http::trace::TraceLayer` loggue méthode, chemin, statut et durée.

## 6. Pièges à éviter

1. Tester sur un port fixe (`127.0.0.1:3000`) : collisions entre tests parallèles.
   Préférer `oneshot`, ou lier sur `127.0.0.1:0` (port éphémère) pour un E2E.
2. `std::thread::sleep(1s)` pour « attendre que le serveur démarre » : lent et
   flaky ; utiliser une boucle de healthcheck avec timeout.
3. Partager une base SQLite fichier entre tests qui s'exécutent en parallèle :
   verrouillage `database is locked`. `sqlite::memory:` par test est idéal.
4. Committer `.env` ou un secret JWT : utiliser `.gitignore` dès le départ.
5. `cargo test --release` en CI sans cache : inutilement long ; le debug suffit
   pour la logique, le release est pour l'image finale.

## 7. Exercices

Complétez `src/lib.rs`. Dépendances : `axum = "0.8"`, `serde` (derive),
`serde_json`, `tokio` (full), `tower` (util).

### Exercice 1 — `app() -> axum::Router`

Routes :
- `GET /health` -> 200 `{"status":"ok"}`
- `POST /echo` -> 200 avec le JSON reçu (`Json<Value> -> Json<Value>`)
- `GET /version` -> 200 `{"version": env!("CARGO_PKG_VERSION")}`

### Exercice 2 — `body_json(resp: axum::response::Response) -> serde_json::Value`

Lit tout le body via `axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap()`
et retourne `serde_json::from_slice(&bytes).unwrap()`.

## 8. Vérification

```powershell
.\verify.ps1
```
