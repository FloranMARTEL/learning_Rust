# Chapitre 22 — Axum

Nous avons les données (chapitre 21) ; il faut maintenant les servir sur HTTP.
**Axum** est le framework web de l'écosystème Tokio : léger, typé, sans
réflexion, et construit sur Tower et Hyper.

## 1. La pile, simplement

| Brique | Rôle | Analogie |
|---|---|---|
| **Tokio** | Runtime async : exécute les tâches I/O sans bloquer les threads | scheduler Go, event loop Node.js |
| **Hyper** | Serveur/client HTTP bas niveau : parse les octets, gère les connexions | `net/http` en Go, Netty en Java |
| **Tower** | Abstraction `Service<Request> -> Future<Response>` + middleware | chaîne de middlewares Express / Spring filters |
| **Axum** | Routage, extracteurs, réponses typées au-dessus des trois autres | Gin/Echo (Go), Spring MVC (Java), Express (JS), Laravel (PHP) |

On ne démarre **aucun port** dans les exercices : `Router` implémente
`tower::Service`, donc on lui envoie une requête directement en mémoire avec
`ServiceExt::oneshot`. C'est plus rapide, déterministe et sans conflit de port.

## 2. `Router`, handlers et extracteurs

```rust
use axum::{extract::{Path, State}, routing::{get, post}, Json, Router};

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/todos", post(create_todo).get(list_todos))
        .route("/todos/{id}", get(get_todo).delete(delete_todo))
        .with_state(state)
}
```

- **Syntaxe des paramètres** : Axum 0.8 utilise `{id}` (accolades), pas `:id`
  comme Express ou `/{id}` avec regex.
- **Extracteurs** : chaque argument d'un handler est extrait de la requête :
  - `State<AppState>` : l'état partagé passé à `.with_state(...)` ;
  - `Path<u64>` : le segment `{id}`, désérialisé en `u64` (400 si invalide) ;
  - `Json<CreateTodo>` : le body JSON (400 si JSON invalide ou champs manquants) ;
  - `Query<T>` : la query string `?page=2` (voir chapitre 24) ;
  - `HeaderMap` : les headers bruts, utiles pour `Authorization`.
- L'**ordre des extracteurs qui consomment le body** importe : `Json<...>` doit
  être le dernier (il consomme le flux de lecture une seule fois).
- Un handler est une `async fn` : le runtime peut traiter d'autres requêtes
  pendant un `.await`.

## 3. Réponses : `IntoResponse` et `Json`

Tout type implémentant `IntoResponse` peut être renvoyé :

| Retour | Résultat |
|---|---|
| `&'static str` | 200, `text/plain` |
| `Json<T>` | 200, `application/json` (si `T: Serialize`) |
| `(StatusCode, Json<T>)` | code explicite + JSON |
| `StatusCode` | code sans body (ex. 204, 404) |
| `impl IntoResponse` | permet de renvoyer plusieurs variantes depuis un `match` |

Le statut **201 Created** pour `POST`, **204 No Content** pour `DELETE`, et
**400/404** pour les erreurs sont les conventions à respecter dans les exercices.

## 4. État partagé et concurrence

`AppState { todos: Arc<Mutex<Vec<Todo>>> }` est cloné pour chaque requête :
le `Arc` pointe vers la **même** liste. Le `Mutex` protège la mutation.

> Piège async : ne **jamais** garder un `MutexGuard` (`std::sync::Mutex`) à
> travers un `.await`. Ici les handlers ne font pas d'I/O après le `lock()`,
> donc le verrou est relâché avant la fin de la fonction. Pour une vraie base
> de données, on utilisera un pool SQLx asynchrone (chapitre 23).

## 5. Notion de middleware

Un middleware est un `Service` qui enveloppe le `Router` : il peut lire les
headers, logger, mesurer la durée, vérifier un token, limiter le débit
(rate limit), ajouter des headers CORS, etc. En Axum, on utilise
`axum::middleware::from_fn` ou les couches Tower (`.layer(...)`). Nous en
verrons un exemple concret au chapitre 25 avec l'authentification.

## 6. Tester sans serveur : `oneshot`

```rust
use tower::ServiceExt;

let resp = app(state)
    .oneshot(
        Request::builder()
            .method("GET")
            .uri("/health")
            .body(Body::empty())
            .unwrap(),
    )
    .await
    .unwrap();
assert_eq!(resp.status(), StatusCode::OK);
```

`oneshot` consomme le `Router`, exécute la requête et rend la `Response`, sans
socket ni thread réseau. On lit le body avec `axum::body::to_bytes` puis on le
parse avec `serde_json::from_slice`.

## 7. Analogies rapides

| Langage | Équivalent |
|---|---|
| Go | `http.ServeMux` + `http.HandlerFunc`, `gin.New()` |
| Java / Kotlin | `@RestController`, `@GetMapping`, `@RequestBody` |
| JS / TS | Express `app.get('/todos', ...)`, `res.json()` |
| PHP | Symfony `Router` + `Controller`, Laravel `Route::get()` |

## 8. Pièges à éviter

1. `:id` au lieu de `{id}` : Axum 0.8 ne reconnaît pas la syntaxe Express.
2. Oublier `.with_state(state)` : le `State<AppState>` ne compile pas.
3. Deux extracteurs consommant le body (`Json` puis `Bytes`) : le second échoue.
4. `Path<u64>` rejette `"abc"` avec **400** (pas 404) : c'est le comportement
   par défaut d'Axum, testé dans `checks/hidden/extra.rs`.
5. Verrou `Mutex` maintenu pendant un `.await` : risque de blocage du runtime et
   `!Send` sur le future.

## 9. Exercices

Complétez `src/lib.rs`. Dépendances déjà présentes : `axum = "0.8"`, `serde`
(derive), `serde_json`, `tokio` (full), `tower = { version = "0.5", features = ["util"] }`.

### Exercice 1 — `app(state: AppState) -> axum::Router`

Déclarez les routes :

- `GET /health` -> 200 `"ok"`
- `POST /todos` -> `create_todo`
- `GET /todos` -> `list_todos`
- `GET /todos/{id}` -> `get_todo`
- `DELETE /todos/{id}` -> `delete_todo`
- attachez l'état avec `.with_state(state)`.

### Exercice 2 — `health`

Renvoie `"ok"` avec le statut 200.

### Exercice 3 — `create_todo`

`Json<CreateTodo>` en entrée. Si `input.title.trim().is_empty()` -> 400.
Sinon verrouille `state.todos`, calcule `id = max(id) + 1` (1 si la liste est
vide), pousse `Todo { id, title: input.title, done: false }` et renvoie
`(StatusCode::CREATED, Json(todo))`.

### Exercice 4 — `list_todos`

Renvoie `(StatusCode::OK, Json<Vec<Todo>>)` avec tous les `Todo` dans l'ordre
d'insertion (le vecteur est déjà ordonné par `id`).

### Exercice 5 — `get_todo`

`Path<u64>` : renvoie `(StatusCode::OK, Json(todo))` si trouvé, `StatusCode::NOT_FOUND`
sinon.

### Exercice 6 — `delete_todo`

`Path<u64>` : retire la tâche de la liste ; renvoie `StatusCode::NO_CONTENT`
si `remove` a trouvé un élément, `StatusCode::NOT_FOUND` sinon.

## 10. Vérification

```powershell
.\verify.ps1
```

Les tests (`tests/exercises.rs` et `checks/hidden/extra.rs`) utilisent
`ServiceExt::oneshot` : aucun port n'est ouvert, aucun serveur externe n'est
nécessaire.
