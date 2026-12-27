# Chapitre 24 — Architecture API

Les chapitres 22 et 23 fonctionnent, mais tout dans un seul fichier ne
passera pas à l'échelle. Ce chapitre introduit une **séparation en couches**,
exactement comme on le ferait en Go (`handler / service / repository`), Java
(`controller / service / dao`) ou PHP (`controller / service / repository`).

## 1. Les six couches

```
HTTP  ──>  routes.rs (handlers, extracteurs, statuts)
              │
              ▼
         service.rs (règles métier, validation, orchestration)
              │
              ▼
          repo.rs    (accès aux données : Vec en mémoire ici, SQLx demain)
              │
              ▼
         model.rs    (Todo, CreateTodo, ListResponse<T>)
              │
         error.rs    (AppError -> IntoResponse)
```

| Module | Responsabilité | Ne doit jamais… |
|---|---|---|
| `model.rs` | Structures de données (DTO / domaine) | contenir de la logique SQL ou HTTP |
| `error.rs` | `AppError` + mapping HTTP uniforme | dépendre du dépôt |
| `repo.rs` | Persistance (`insert`, `list`, `get`, `delete`) | valider les règles métier |
| `service.rs` | Validation, IDs, règles métier | manipuler `StatusCode` ou `Request` |
| `routes.rs` | Routage, extracteurs, codes HTTP | accéder directement au dépôt |
| `lib.rs` | Exposition des modules + `app()` | contenir des handlers |

**Pourquoi cette séparation ?** On peut remplacer `TodoRepo` (Vec) par un
`TodoRepo` SQLx **sans toucher une ligne de `service.rs` ni de `routes.rs`**,
et tester le service sans lancer de serveur.

## 2. État partagé : `Arc<Mutex<...>>`

`TodoRepo` dérive `Clone` car il contient `Arc<Mutex<Vec<Todo>>>`. Chaque
handler reçoit un clone bon marché du même `Arc` via `State<TodoRepo>` (ou
`State<AppState>` dans un projet plus grand).

En production, l'état contient plutôt :

```rust
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: SqlitePool,       // déjà thread-safe et clonable
    pub jwt_secret: Arc<String>,
}
```

Le **pool SQLx** remplace avantageusement `Arc<Mutex<Vec<_>>>` : pas de verrou
global, et les requêtes sont async.

## 3. Erreurs uniformes

`AppError` implémente `IntoResponse` une seule fois :

```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self { ... };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
```

Grâce à `AppResult<T> = Result<T, AppError>`, les handlers écrivent simplement
`service::create_todo(&repo, input)?` et l'erreur est convertie automatiquement
en 400 / 404 / 500 avec un corps JSON identique pour toute l'API. C'est
l'équivalent d'un `@ControllerAdvice` (Spring), d'un middleware d'erreur
(Express) ou d'un `ProblemDetails` (.NET).

## 4. Validation, pagination, configuration, observabilité

- **Validation** : dans le service, avant toute écriture (`title.trim()`.non vide).
  La couche HTTP ne fait que désérialiser la forme JSON.
- **Pagination** : `ListResponse<T> { items, total }` enveloppe la réponse ;
  sur une collection, `Query<PageParams { page, limit }>` permet de limiter les
  résultats (ex. `?page=2&limit=20`, bornes `limit` dans `1..=100`).
- **Configuration** : lues depuis les variables d'environnement au démarrage
  (`DATABASE_URL`, `JWT_SECRET`, `PORT`), jamais codées en dur en production.
- **Tracing / logging** : `tracing::info!(id = %todo.id, "todo créé")` et une
  couche `TraceLayer` (tower-http) loggent chaque requête avec un `request_id`.
  En Go : `slog` / Zap ; en Java : SLF4J ; en JS : Pino ; en PHP : Monolog.

## 5. Analogies

| Couche Rust | Go | Java / Spring | JS / Express | PHP / Symfony |
|---|---|---|---|---|
| `routes.rs` | `http.Handler` / Gin router | `@RestController` | `app.get()` | `Controller` |
| `service.rs` | `Service` struct | `@Service` | `service.js` | `Service` |
| `repo.rs` | `Repository` interface | `@Repository` / DAO | `repository.js` | `Repository` |
| `model.rs` | struct + tags JSON | DTO / Entity | interface TS | Entity / DTO |
| `error.rs` | erreur + `http.Error` | `@ControllerAdvice` | error middleware | Exception listener |

## 6. Pièges à éviter

1. Mettre la validation uniquement dans le handler : le service devient
   contournable depuis un autre appelant (tâche de fond, test, CLI).
2. Faire fuir `axum::http::StatusCode` jusqu'au `repo.rs` : le dépôt ne connaît
   pas le protocole HTTP.
3. Cloner le `Vec` complet à chaque accès : ici c'est un exercice ; avec une
   vraie base on filtre en SQL (`LIMIT`/`OFFSET`).
4. Exposer `AppError::Internal(e)` avec le message brut au client en
   production : logger le détail, renvoyer un message générique.
5. Oublier `Arc` autour de la config partagée : `State` exige un type `Clone`.

## 7. Exercices

Complétez les six fichiers de `src/`. Dépendances : `axum = "0.8"`, `serde`
(derive), `serde_json`, `tokio` (full), `tower` (util), `tracing`, `uuid`
(`v4`, `serde`).

### Exercice 1 — `src/error.rs`

```rust
pub enum AppError { BadRequest(String), NotFound, Internal(String) }
pub type AppResult<T> = Result<T, AppError>;
```

Implémentez `IntoResponse` : 400 / 404 / 500 avec `Json({"error": "..."})`.

### Exercice 2 — `src/model.rs`

Structures déjà déclarées : `Todo { id: String, title: String, done: bool }`,
`CreateTodo { title: String }`, `ListResponse<T> { items: Vec<T>, total: usize }`.

### Exercice 3 — `src/repo.rs`

`TodoRepo { inner: Arc<Mutex<Vec<Todo>>> }` avec `insert(&self, todo) -> Todo`,
`list(&self) -> Vec<Todo>`, `get(&self, id: &str) -> Option<Todo>`,
`delete(&self, id: &str) -> bool`. Les clones partagent le même `Arc`.

### Exercice 4 — `src/service.rs`

- `create_todo(&repo, input) -> AppResult<Todo>` : titre vide (`trim()`) →
  `BadRequest`, sinon `id = Uuid::new_v4().to_string()`, `done = false`,
  insertion et retour.
- `list_todos(&repo) -> AppResult<ListResponse<Todo>>` : `items` + `total`.
- `get_todo(&repo, id) -> AppResult<Todo>` : `NotFound` si absent.
- `delete_todo(&repo, id) -> AppResult<()>` : `NotFound` si absent.

### Exercice 5 — `src/routes.rs`

`pub fn router(repo: TodoRepo) -> Router` : `GET /health` -> 200 `"ok"`,
`POST /todos` -> 201, `GET /todos` -> 200 `ListResponse`, `GET /todos/{id}` ->
200 ou 404, `DELETE /todos/{id}` -> 204 ou 404, avec `.with_state(repo)`.

### Exercice 6 — `src/lib.rs`

Expose les modules et `pub fn app() -> Router` = `routes::router(TodoRepo::default())`.

## 8. Vérification

```powershell
.\verify.ps1
```
