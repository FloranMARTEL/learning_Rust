# Chapitre 25 — Authentification & sécurité

Une API publique ne peut pas faire confiance à ce que le client envoie : il
faut prouver **qui** appelle (authentification) puis **ce qu'il a le droit de
faire** (autorisation). Ce chapitre couvre les deux briques standards :
**Argon2** pour les mots de passe et **JWT** pour la session stateless.

## 1. Ne jamais stocker un mot de passe en clair

On stocke un **hash salé et lent** :

```
mot_de_passe + sel aléatoire ── Argon2id ──> $argon2id$v=19$m=...$sel$hash
```

- **Sel aléatoire** : deux utilisateurs avec le même mot de passe ont deux
  hashes différents ; impossible d'utiliser une table pré-calculée (rainbow table).
- **Lent par conception** : Argon2id consomme mémoire et temps, ce qui rend le
  brute-force coûteux (contrairement à SHA-256, qui est *trop rapide*).
- **Vérification** : on ne « déhache » jamais ; on recalcule avec le sel contenu
  dans le hash PHC et on compare en temps constant.

Crate : `argon2` (`Argon2::default()`, `SaltString::generate(&mut OsRng)`,
`PasswordHasher`, `PasswordVerifier`, `PasswordHash`).

**Analogies :** Go `golang.org/x/crypto/argon2`, Java/BCrypt (`spring-security`),
JS `bcrypt`/`argon2`, PHP `password_hash(..., PASSWORD_ARGON2ID)` +
`password_verify`.

## 2. JWT (JSON Web Token)

Un JWT est composé de trois parties séparées par des points :
`header.payload.signature`, encodées en base64url.

```json
{ "sub": "user-42", "role": "user", "exp": 1893456000 }
```

- `sub` (*subject*) : l'identifiant de l'utilisateur ;
- `role` : le rôle pour l'autorisation ;
- `exp` : date d'expiration en secondes UNIX, vérifiée à chaque décodage.

La signature **HS256** utilise une clé secrète partagée (`secret: &[u8]`) :
toute modification du payload invalide la signature. Ce n'est **pas du chiffrement**
: le contenu est lisible par le client, seulement *intégrité et authenticité*.

Flux classique :

1. `POST /auth/login` : vérifie le mot de passe avec Argon2 puis émet un JWT.
2. Le client l'envoie sur chaque requête : `Authorization: Bearer <token>`.
3. Le serveur décode le JWT, vérifie signature + `exp`, puis charge l'utilisateur.

Crate : `jsonwebtoken` (`EncodingKey::from_secret`, `DecodingKey::from_secret`,
`Validation::new(Algorithm::HS256)`, `encode`, `decode::<Claims>`).

> **Piège** : `Validation` applique par défaut une tolérance (`leeway`) de
> 60 s sur `exp` ; pour un test d'expiration immédiate, il faut ajuster
> `validation.leeway = 0`.

## 3. Middleware / extracteur d'authentification

En Axum, on encapsule la logique dans un **extracteur** qui implémente
`FromRequestParts<S>` :

```rust
pub struct AuthUser(pub String);

impl<S: Send + Sync> FromRequestParts<S> for AuthUser {
    type Rejection = AppError; // 401 Unauthorized
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // lit Authorization: Bearer <token>, decode_jwt(...), retourne AuthUser(claims.sub)
    }
}
```

Ensuite un handler déclare simplement `user: AuthUser` : toute requête sans
token valide est rejetée avant même d'entrer dans le handler. C'est l'équivalent
d'un middleware `auth` en Express, d'un filtre `JWTAuthenticationFilter` en
Spring ou d'un `http.Handler` wrapper en Go.

### Rôles

`role_allowed(role, required)` : `"admin"` passe partout, sinon il faut une
égalité exacte. Pour des permissions fines (scopes), on utilise plutôt un
ensemble (`HashSet<&str>`) ou des claims `permissions: Vec<String>`.

## 4. Autres mesures à connaître

| Sujet | Principe |
|---|---|
| **CORS** | Origines autorisées pour un navigateur (`tower-http::cors::CorsLayer`) ; ne jamais mettre `*` avec credentials |
| **Rate limiting** | Limiter le nombre de requêtes par IP (anti brute-force sur `/auth/login`) |
| **Secrets** | `JWT_SECRET`, `DATABASE_URL` dans l'environnement ou un gestionnaire (Vault, AWS Secrets Manager) ; **jamais** dans le code ni git |
| **HTTPS / HSTS** | Chiffrement en transit ; `tower-http` pour les headers de sécurité |
| **Validation des entrées** | Longueur max du mot de passe, format d'email, échappement SQL |
| **Rotation / révocation** | JWT court (15 min) + refresh token stocké en base, ou liste de révocation |

## 5. Pièges à éviter

1. Stocker un mot de passe avec `sha2` ou `md5` : trop rapide, non salé.
2. Mettre le secret JWT en dur dans `src/lib.rs`.
3. Accepter un token sans vérifier `exp` ni l'algorithme (vulnérabilité
   « alg: none »). Toujours fixer `Algorithm::HS256` dans `Validation`.
4. Croire que le payload JWT est secret : il est seulement signé.
5. Faire confiance à un `role` envoyé par le client dans le body : il doit
   venir du **token vérifié** (et idéalement de la base).
6. Comparer un mot de passe avec `==` : utiliser la comparaison en temps
   constant fournie par `password_hash`.

## 6. Exercices

Complétez `src/lib.rs`. Dépendances : `axum = "0.8"`, `serde` (derive),
`serde_json`, `tokio` (full), `tower` (util), `argon2 = "0.5"`,
`jsonwebtoken = "9"`, `uuid` (`v4`, `serde`).

### Exercice 1 — `hash_password`

```rust
pub fn hash_password(password: &str) -> Result<String, String>
```

Génère un `SaltString` aléatoire via `OsRng`, hache avec
`Argon2::default().hash_password(password.as_bytes(), &salt)` et renvoie
`hash.to_string()` (mappe l'erreur en `String`).

### Exercice 2 — `verify_password`

```rust
pub fn verify_password(password: &str, hash: &str) -> Result<bool, String>
```

Parse `PasswordHash::new(hash)` (erreur -> `Err(String)`), puis
`Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok()`
→ `Ok(bool)`.

### Exercice 3 — `create_jwt`

```rust
pub fn create_jwt(user_id: &str, role: &str, secret: &[u8], ttl_seconds: u64) -> Result<String, String>
```

Construit `Claims { sub: user_id.into(), role: role.into(), exp: now + ttl_seconds }`
où `now` est `SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()`, puis
`jsonwebtoken::encode(&Header::default(), &claims, &EncodingKey::from_secret(secret))`.

### Exercice 4 — `decode_jwt`

```rust
pub fn decode_jwt(token: &str, secret: &[u8]) -> Result<Claims, String>
```

`jsonwebtoken::decode::<Claims>(token, &DecodingKey::from_secret(secret), &Validation::new(Algorithm::HS256))`
et renvoie `claims` (ou l'erreur convertie en `String`).

### Exercice 5 — `role_allowed`

```rust
pub fn role_allowed(role: &str, required: &str) -> bool
```

`role == "admin" || role == required`.

## 7. Vérification

```powershell
.\verify.ps1
```
