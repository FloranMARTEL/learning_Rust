# Chapitre 21 — HTTP & JSON (`serde`)

Bienvenue dans la partie 4. Jusqu'ici nous savons écrire du Rust structuré,
async et sûr ; il est temps d'en faire un service réel. Avant d'installer un
framework web, nous posons les deux briques fondamentales de toute API REST :
**HTTP** et **JSON**, avec la sérialisation `serde`.

## 1. HTTP en 10 minutes

Une requête HTTP contient :

- une **méthode** : `GET` (lire), `POST` (créer), `PUT`/`PATCH` (modifier),
  `DELETE` (supprimer) ;
- une **URL** : `/todos/42?page=1` (chemin + query string) ;
- des **headers** : `Content-Type: application/json`, `Authorization: Bearer ...` ;
- un **body** (corps) : les données envoyées, souvent du JSON.

La réponse contient un **code de statut** et un body :

| Code | Sens | Usage typique |
|---|---|---|
| 200 OK | Succès | `GET`, `PATCH` |
| 201 Created | Ressource créée | `POST` |
| 204 No Content | Succès sans body | `DELETE` |
| 400 Bad Request | Entrée invalide | validation échouée |
| 401 Unauthorized | Pas (ou mauvais) identifiant | JWT absent/invalide |
| 403 Forbidden | Identifié mais non autorisé | rôle insuffisant |
| 404 Not Found | Ressource absente | ID inconnu |
| 409 Conflict | État incompatible | email déjà pris |
| 500 Internal Server Error | Bug serveur | erreur inattendue |

**Analogies :**
- Go : `net/http`, `http.StatusBadRequest`, `json.NewDecoder(r.Body)` ;
- Java/Kotlin : Spring `@RestController`, `@RequestBody`, `ResponseEntity` ;
- JS/TS : Express `req.body`, `res.status(400).json(...)` ;
- PHP : Symfony `Request`/`JsonResponse`, `$_SERVER['REQUEST_METHOD']`.

Rust ne fournit pas de serveur HTTP dans la bibliothèque standard : un
framework (Axum au chapitre 22) s'en chargera. Ici nous manipulons déjà les
**données** qui transitent.

## 2. JSON et `serde`

JSON est un format texte : objets `{"clé": valeur}`, tableaux `[...]`,
nombres, chaînes, booléens, `null`.

`serde` (*serialize / deserialize*) est le standard Rust de conversion entre
structures Rust et formats de données. Il sépare :

- le **trait** `Serialize` (Rust → format) et `Deserialize` (format → Rust) ;
- le **format** : `serde_json` pour JSON, `toml`, `serde_yaml`, etc.

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}
```

- `#[derive(Serialize)]` génère le code de sérialisation à la compilation
  (équivalent conceptuel de Jackson en Java, `encoding/json` en Go, Pydantic en
  Python), **sans réflexion à l'exécution**.
- Par défaut, serde utilise les noms de champs Rust (`snake_case`).
  `#[serde(rename_all = "camelCase")]` convertit `first_name` en `"firstName"`.
  Sur `id`, `name`, `email` le résultat est identique, mais l'attribut pose la
  convention pour toute l'API.
- `serde_json::to_string(&value)` renvoie `Result<String, serde_json::Error>` ;
  `serde_json::from_str::<T>(s)` renvoie `Result<T, serde_json::Error>`.
  En Rust, **rien n'est supposé valide** : on propage ou on mappe l'erreur.

> Piège classique : un champ `u64` ne peut pas être désérialisé depuis une
> chaîne `"7"` sans attribut spécifique. Les tests vérifient ce rejet.

## 3. Validation manuelle et erreurs typées

Contrairement à Pydantic ou à certaines configurations Jackson, serde ne
valide que la **forme** (types présents), pas le **sens** (nom vide, email sans
`@`). On écrit donc une fonction de validation explicite qui renvoie un
`Result<(), ApiError>`.

Le point clé d'une API propre : **une enum d'erreurs métier**, puis un mapping
unique vers le code HTTP et le corps JSON `{"error": "..."}`.

```rust
pub enum ApiError {
    BadRequest(String), // 400
    NotFound,           // 404
    Conflict(String),   // 409
}
```

Ainsi les handlers ne bricolent jamais de chaînes d'erreur : ils renvoient
`ApiError`, et la couche HTTP décide du statut. C'est exactement le rôle de
`#[derive(thiserror::Error)]` combiné à un `IntoResponse` dans les chapitres
suivants.

**Analogies :**
- Go : `if err != nil { http.Error(w, ..., http.StatusBadRequest); return }`
- Java : `@ExceptionHandler` + exception métier
- JS : middleware d'erreur Express `err.status`
- PHP : exception métier attrapée par un listener Symfony

## 4. Pièges à éviter

1. **Confondre `Deserialize` et validation** : `"email": "abc"` est un `String`
   valide pour serde, mais invalide pour le métier.
2. **Accepter `0` comme identifiant** : les bases auto-incrémentées commencent à
   1 ; `parse_id_param("0")` doit être un `BadRequest`.
3. **Utiliser `unwrap()` sur du JSON externe** : une requête malformée ferait
   paniquer le serveur. Toujours `Result`.
4. **Oublier `trim()`** : `"   "` n'est pas un nom.
5. **Mélanger plusieurs formats d'erreur** : un seul `{"error": "..."}` pour
   toute l'API simplifie les clients.

## 5. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfait
le contrat. Dépendances : `serde = { version = "1", features = ["derive"] }`,
`serde_json = "1"`.

### Exercice 1 — `UserDto` et `CreateUser`

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto { pub id: u64, pub name: String, pub email: String }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUser { pub name: String, pub email: String }
```

Les deux structures sont déjà déclarées ; vérifiez que les derives et
`rename_all` sont bien présents.

### Exercice 2 — `ApiError::status_code`

```rust
pub fn status_code(&self) -> u16
```

`BadRequest(_)` → `400`, `NotFound` → `404`, `Conflict(_)` → `409`.

### Exercice 3 — `ApiError::error_body`

```rust
pub fn error_body(&self) -> serde_json::Value
```

Retourne `{"error": "..."}` : le message porté par `BadRequest(msg)` /
`Conflict(msg)`, ou un message non vide pour `NotFound` (un seul champ `error`).

### Exercice 4 — `validate_create`

```rust
pub fn validate_create(input: &CreateUser) -> Result<(), ApiError>
```

`name.trim().is_empty()` ou `!input.email.contains('@')` →
`Err(ApiError::BadRequest(...))`, sinon `Ok(())`.

### Exercice 5 — `user_to_json` / `user_from_json`

```rust
pub fn user_to_json(user: &UserDto) -> String
pub fn user_from_json(s: &str) -> Result<UserDto, serde_json::Error>
```

Respectivement `serde_json::to_string(user).unwrap()` (la sérialisation d'un
`UserDto` ne peut pas échouer) et `serde_json::from_str(s)`.

### Exercice 6 — `parse_id_param`

```rust
pub fn parse_id_param(s: &str) -> Result<u64, ApiError>
```

`Ok(id)` si `s` parse en `u64` et `id >= 1` ; sinon
`Err(ApiError::BadRequest(...))`.

## 6. Vérification

Depuis `chapitre-21-http-et-json` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` compilent avec les `todo!()`
et échouent à l'exécution tant que les exercices ne sont pas terminés.
