# Chapitre 23 — SQLx + SQLite

Au chapitre 22, les tâches vivaient dans un `Vec` en mémoire : elles
disparaissaient à chaque redémarrage. Place à la persistance avec **SQLite**
(base embarquée en un fichier, sans serveur à installer) et **SQLx** (accès SQL
asynchrone).

## 1. Pourquoi SQLx ?

- **Async natif** : les requêtes sont `.await`, sans bloquer un worker Tokio
  (contrairement à `rusqlite` ou à un pilote JDBC synchrone).
- **Requêtes paramétrées** (`?` en SQLite) : les valeurs ne sont jamais
  concaténées dans la chaîne SQL, ce qui élimine les injections SQL.
- **Vérification à la compilation** : `query_as!` vérifie le SQL contre une
  vraie base via `DATABASE_URL` ou un cache offline (`sqlx-cli prepare`). C'est
  puissant mais exige une base disponible au build ; ici nous restons avec les
  fonctions **runtime** `sqlx::query` / `sqlx::query_as` + `FromRow`, plus
  simples et totalement autonomes.
- **Mapping typé** : `#[derive(sqlx::FromRow)]` transforme une ligne SQL en
  struct Rust, comme un ORM léger sans magie.

**Analogies :**
- Go : `database/sql` + `modernc.org/sqlite`, `rows.Scan(&id, &title)`
- Java / Kotlin : JDBC / Exposed / jOOQ, `ResultSet` → DTO
- JS / TS : `better-sqlite3`, Prisma, Drizzle
- PHP : PDO (`prepare` / `execute` / `fetch`), Doctrine DBAL

## 2. Pool et SQLite en mémoire

```rust
SqlitePoolOptions::new()
    .max_connections(1)
    .connect("sqlite::memory:")
    .await?
```

Un **pool** réutilise des connexions au lieu d'en ouvrir une par requête.

> **Piège crucial** : `sqlite::memory:` crée une base **par connexion**. Avec
> `max_connections(4)`, la migration pourrait s'exécuter sur la connexion 1 et
> `SELECT` sur la connexion 2 → « no such table ». D'où `max_connections(1)`
> dans `create_pool`, et le même réflexe dans tous les tests autonomes.

## 3. Migrations

Une migration est un script SQL versionné qui fait évoluer le schéma. Ici une
seule instruction idempotente :

```sql
CREATE TABLE IF NOT EXISTS todos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    done INTEGER NOT NULL DEFAULT 0
);
```

`IF NOT EXISTS` rend `run_migrations` appelable plusieurs fois sans erreur.
En production on utilise `sqlx migrate run` avec des fichiers
`migrations/0001_init.sql`, `migrations/0002_...sql`.

## 4. `query`, `query_as`, `FromRow`

- `sqlx::query("INSERT INTO todos (title) VALUES (?)").bind(title).execute(pool).await?`
  renvoie un `SqliteQueryResult` (`last_insert_rowid()`, `rows_affected()`).
- `sqlx::query_as::<_, TodoRow>("SELECT id, title, done FROM todos ORDER BY id")`
  + `.fetch_all(pool)` / `.fetch_optional(pool)` mappe directement en `TodoRow`.

Le type `bool` de `TodoRow` correspond à un `INTEGER` SQLite `0`/`1` : SQLx
effectue la conversion automatiquement. Le `id` est `i64` car SQLite stocke
les entiers sur 64 bits signés (contrairement au `u64` du chapitre 22).

## 5. Transactions (notion)

Une transaction regroupe plusieurs requêtes en « tout ou rien » :

```rust
let mut tx = pool.begin().await?;
sqlx::query("...").bind(...).execute(&mut *tx).await?;
sqlx::query("...").bind(...).execute(&mut *tx).await?;
tx.commit().await?;
```

Si la seconde échoue, `tx` est droppée et la première est annulée. Utile pour
« créer un utilisateur ET son profil » par exemple.

## 6. Mapping des erreurs

Les fonctions retournent `Result<_, sqlx::Error>`. Dans une API (chapitre 24),
on convertit `sqlx::Error::RowNotFound` en `404`, une violation de contrainte
`UNIQUE` en `409`, et toute autre erreur en `500` — jamais `unwrap()` dans un
handler.

## 7. Pièges à éviter

1. `max_connections` > 1 sur `sqlite::memory:` : base vide pour les autres
   connexions.
2. Concaténer la valeur dans le SQL (`format!("... '{}'", title)`) : injection
   SQL. Toujours `.bind(...)`.
3. Attendre `u64` pour un `id` SQLite : utiliser `i64`.
4. Oublier `ORDER BY id` : l'ordre de retour d'un `SELECT` sans `ORDER BY`
   n'est pas garanti.
5. Garder une connexion/transaction ouverte à travers une opération longue :
   SQLite ne permet qu'un écrivain à la fois.

## 8. Exercices

Complétez `src/lib.rs`. Dépendances : `sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite"] }`,
`tokio = { version = "1", features = ["full"] }`, `serde` (derive).

### Exercice 1 — `create_pool`

```rust
pub async fn create_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error>
```

Crée un pool avec `max_connections(1)` et se connecte à `database_url`.

### Exercice 2 — `run_migrations`

```rust
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error>
```

Exécute le `CREATE TABLE IF NOT EXISTS todos (...)` donné plus haut.

### Exercice 3 — `TodoRow`

Dérive déjà `Debug, Clone, PartialEq, FromRow, Serialize, Deserialize` avec
`id: i64`, `title: String`, `done: bool`.

### Exercice 4 — `insert_todo`

```rust
pub async fn insert_todo(pool: &SqlitePool, title: &str) -> Result<TodoRow, sqlx::Error>
```

Insère `(title, 0)` et retourne la ligne créée (avec son `id` autogénéré).
Par exemple via `INSERT ... RETURNING id, title, done` + `fetch_one`, ou
`execute` puis `last_insert_rowid()` et `find_todo`.

### Exercice 5 — `list_todos`

```rust
pub async fn list_todos(pool: &SqlitePool) -> Result<Vec<TodoRow>, sqlx::Error>
```

`SELECT ... ORDER BY id` → `Vec<TodoRow>` (vide si la table est vide).

### Exercice 6 — `find_todo`

```rust
pub async fn find_todo(pool: &SqlitePool, id: i64) -> Result<Option<TodoRow>, sqlx::Error>
```

`SELECT ... WHERE id = ?` → `fetch_optional`.

### Exercice 7 — `delete_todo`

```rust
pub async fn delete_todo(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error>
```

`DELETE FROM todos WHERE id = ?` → `result.rows_affected() > 0`.

## 9. Vérification

```powershell
.\verify.ps1
```

Tous les tests sont `#[tokio::test]` sur `sqlite::memory:` : aucune base
externe, aucun fichier disque, aucun serveur.
