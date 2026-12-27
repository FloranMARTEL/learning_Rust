# Chapitre 27 — Projet final (capstone)

C'est le moment de réunir **toute la partie 4** dans une vraie API REST :
authentification JWT, mots de passe hachés, persistance SQLite, ownership des
ressources, pagination, erreurs uniformes et tests d'acceptation.

> **Règle du cours** : aucun corrigé. Tous les corps de fonctions dans `src/`
> sont `todo!()` ; `tests/acceptance.rs` et `checks/hidden/extra.rs` sont la
> spécification exécutable.

## 1. Cahier des charges

### Stack

`axum 0.8` · `tokio` · `tower` · `sqlx` (`runtime-tokio`, `sqlite`) ·
`serde` / `serde_json` · `argon2` · `jsonwebtoken` · `uuid` (`v4`, `serde`).

Base : `sqlite::memory:` avec `max_connections(1)` (donc **aucun fichier, aucun
serveur externe**). `pub async fn app() -> Router` initialise le store et les
tables à chaque test : chaque test démarre avec une base propre.

### Endpoints

| Méthode & chemin | Auth | Corps | Succès | Erreurs |
|---|---|---|---|---|
| `GET /health` | non | — | 200 `{"status":"ok"}` | — |
| `POST /auth/register` | non | `{"email","password"}` | 201 `AuthResponse` | 400, 409 |
| `POST /auth/login` | non | `{"email","password"}` | 200 `AuthResponse` | 400, 401 |
| `GET /tasks` | Bearer | query `page`, `limit`, `done` | 200 `TaskPage` | 400, 401 |
| `POST /tasks` | Bearer | `{"title"}` | 201 `Task` | 400, 401 |
| `GET /tasks/{id}` | Bearer | — | 200 `Task` | 401, 404 |
| `PATCH /tasks/{id}` | Bearer | `{"title"?,"done"?}` | 200 `Task` | 400, 401, 404 |
| `DELETE /tasks/{id}` | Bearer | — | 204 | 401, 404 |

### Règles métier

1. **Register** : email contenant `'@'` et mot de passe non vide ; email unique
   (sinon 409). Le mot de passe est haché par Argon2id avant stockage.
2. **Login** : email + mot de passe vérifiés par Argon2 ; token JWT HS256 signé
   avec `JWT_SECRET` (ou clé de dev), `sub = user.id`, `exp = now + 24h`.
3. **Auth** : header `Authorization: Bearer <token>` ; token absent/invalide/expiré
   → 401 (extracteur `AuthUser`).
4. **Ownership** : toutes les opérations sur une tâche filtrent par
   `owner_id = claims.sub`. Une tâche d'un autre utilisateur est **invisible** :
   on renvoie 404 (pas 403), pour ne pas révéler son existence.
5. **Pagination** : `page >= 1` (défaut 1), `1 <= limit <= 100` (défaut 20) ;
   hors bornes → 400. `TaskPage { items, total, page, limit }` où `total` est
   le nombre de tâches correspondant au filtre `done` **avant** pagination.
6. **Erreurs** : une seule forme JSON `{"error": "..."}` pour tous les statuts.

### Schéma SQLite

```sql
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    owner_id TEXT NOT NULL,
    title TEXT NOT NULL,
    done INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (owner_id) REFERENCES users(id)
);
```

## 2. Architecture des modules

```
src/
├── lib.rs      -> pub mod ... ; pub async fn app() -> Router
├── error.rs    -> AppError + IntoResponse + AppResult<T>
├── model.rs    -> Register, Login, User, AuthResponse, CreateTask,
│                  UpdateTask, Task, TaskPage, TaskQuery
├── auth.rs     -> AuthUser (FromRequestParts), secret_key,
│                  hash_password, verify_password, create_token, decode_token
├── store.rs    -> Store (SqlitePool), StoredUser, CRUD SQL paramétré
└── routes.rs   -> router(store) + handlers async
```

Le flux d'une requête `POST /tasks` :

```
Json<CreateTask> ─> routes::create ─> service/validation
   └─ AuthUser (JWT)                     └─ store::insert_task(owner_id, title)
                                              └─ SQLx .bind(...) ─> SQLite
```

**Analogies :**
- Go : `chi`/`gin` + `bcrypt`/`argon2` + `jwt-go` + `database/sql`
- Java : Spring Security (`UserDetailsService`, `JwtAuthenticationFilter`) +
  `@Repository` JPA
- JS : Express + `passport-jwt` + `better-sqlite3`
- PHP : Symfony Security (JWT bundle) + Doctrine Repository

## 3. OpenAPI / documentation (notion)

En production, on expose un document OpenAPI 3 (anciennement Swagger) décrivant
chaque route, schéma JSON et code de statut. En Rust l'ecosystème propose
`utoipa` (`#[derive(OpenApi, ToSchema)]` + `#[utoipa::path(...)]`) servi par
`SwaggerUi` : la doc reste **générée depuis les types Rust**, donc toujours
synchronisée. On peut aussi rédiger `openapi.yaml` à la main et le valider en
CI avec `openapi-generator`.

## 4. Jalons (ordres de travail recommandés)

1. **Jalon 1 — Squelette & erreurs** : `error.rs` (`IntoResponse` 400/401/404/409/500)
   et `model.rs` (tous les DTO avec `#[serde(rename_all = "camelCase")]`).
2. **Jalon 2 — Base de données** : `store.rs` (`new` avec `max_connections(1)`,
   migrations idempotentes, `insert_user` / `find_user_by_email`, CRUD tâches
   toujours filtré par `owner_id`, requêtes `.bind(...)`).
3. **Jalon 3 — Authentification** : `auth.rs` (Argon2id + sel aléatoire,
   JWT HS256 avec `exp`, extracteur `AuthUser` lisant `Authorization: Bearer`).
4. **Jalon 4 — Routes publiques** : `GET /health`, `POST /auth/register`
   (validation email/mot de passe, 409 doublon), `POST /auth/login` (401).
5. **Jalon 5 — Routes protégées** : `GET/POST /tasks`, `GET/PATCH/DELETE
   /tasks/{id}` avec `AuthUser` en extracteur et ownership systématique.
6. **Jalon 6 — Pagination** : `TaskQuery`, bornes `page` et `limit`,
   `COUNT(*)` + `LIMIT ? OFFSET ?` calculé en `usize` (`(page - 1) * limit`).
7. **Jalon 7 — Validation finale** : `.\verify.ps1` puis
   `.\scripts\verify-partie-4.ps1` puis `.\scripts\verify-all.ps1`.

## 5. Pièges spécifiques au capstone

- **Oublier `max_connections(1)`** sur `sqlite::memory:` : les tables créées sur
  une connexion sont invisibles sur une autre.
- **Filtrer `WHERE id = ?` sans `AND owner_id = ?`** : faille d'ownership
  (IDOR). Tous les accès à une tâche doivent être scope par propriétaire.
- **Stocker le mot de passe en clair** ou utiliser `sha2` : interdit.
- **Accepter un JWT sans vérifier la signature/expiration** : `Validation::new(Algorithm::HS256)`.
- **Garder un `MutexGuard` sur un `.await`** : ici on n'utilise pas de Mutex,
  le pool SQLx est asynchrone et `Clone`.
- **Concaténer `page`/`limit` dans le SQL** : utiliser `.bind(...)` (même pour
  les entiers), et borner `limit` pour éviter les requêtes massives.
- **Ordre des extracteurs** : `Json<T>` (qui consomme le body) en dernier.

## 6. Contrats des fonctions à implémenter

Se reporter aux doc-comments `///` dans chaque fichier de `src/` : ils donnent
la signature exacte et le comportement attendu. En résumé :

- `auth.rs` : `hash_password`, `verify_password`, `create_token`, `decode_token`,
  `secret_key`, `AuthUser: FromRequestParts<S, Rejection = AppError>`.
- `error.rs` : `impl IntoResponse for AppError` → JSON `{"error": "..."}`.
- `store.rs` : `Store::new`, `Store::in_memory`, `insert_user`,
  `find_user_by_email`, `insert_task`, `list_tasks`, `find_task`, `update_task`,
  `delete_task`.
- `routes.rs` : `router(store: Store) -> Router` (8 routes du tableau).
- `lib.rs` : `pub async fn app() -> Router` = `router(Store::in_memory().await.unwrap())`.

## 7. Vérification

```powershell
.\verify.ps1
```

`tests/acceptance.rs` couvre register/login, 401 sans JWT, CRUD complet,
ownership entre Alice et Bob, pagination et validation.
`checks/hidden/extra.rs` ajoute l'isolation des listes, les pages au-delà de la
fin, le format des erreurs et le JSON malformé.
