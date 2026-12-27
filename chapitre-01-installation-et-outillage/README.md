# Chapitre 1 — Installation & outillage

Bienvenue dans Rust. Ce chapitre installe la chaîne d'outils, explique comment
Cargo organise un projet, situe les crates de l'écosystème que nous utiliserons
plus tard, et termine par quatre exercices sur les chaînes de caractères.

## 1. rustup, rustc, cargo

**rustup** est le gestionnaire de toolchains : il installe et met à jour Rust,
ainsi que ses composants (`rustc`, `cargo`, `rustfmt`, `clippy`, `rust-analyzer`,
les cibles de compilation croisée). Sur Windows, téléchargez l'installateur
depuis `https://rustup.rs` et laissez les options par défaut (le `PATH` est
configuré automatiquement ; redémarrez votre terminal).

Vérifiez l'installation :

```powershell
rustc --version
cargo --version
rustup --version
rustup component add rustfmt clippy
rustup update
```

- `rustc` : le compilateur. On l'invoque rarement directement, Cargo le pilote.
- `cargo` : le gestionnaire de projet, de dépendances, de build et de tests.
- `cargo fmt` : formateur de code officiel (`rustfmt`), opinioné et déterministe.
- `cargo clippy` : linter qui détecte les idiomaties discutables et les bugs.
- `rust-analyzer` : serveur LSP pour l'auto-complétion, l'analyse de types et
  les diagnostics en temps réel (extension à installer dans VS Code, JetBrains
  RustRover, Neovim, etc.).

> Rust utilise des **toolchains** (stable / beta / nightly). Le cours utilise
> uniquement `stable`, édition **2021**.

### Prérequis de liaison sur Windows

Le compilateur Rust par défaut sur Windows (`x86_64-pc-windows-msvc`) utilise
l'éditeur de liens de Visual Studio. Si `cargo run` ou `cargo test` échoue avec
un message du type `linker 'link.exe' not found`, deux solutions :

- installer **Build Tools for Visual Studio** avec la charge de travail
  *Développement C++* (recommandé) ;
- ou utiliser la cible GNU, sans Visual Studio :
  `rustup toolchain install stable-x86_64-pc-windows-gnu` puis
  `rustup default stable-x86_64-pc-windows-gnu`.

## 2. Anatomie d'un projet Cargo

Créons un projet :

```powershell
cargo new mon_projet
cd mon_projet
cargo run
```

`cargo new` produit une **bibliothèque** (`src/lib.rs`) ou un **binaire**
(`src/main.rs` avec `cargo new --bin mon_projet`). Les exercices de ce cours
sont des bibliothèques : les tests d'intégration dans `tests/` consomment
l'API publique (`pub`) du crate, exactement comme le ferait un utilisateur externe.

```
mon_projet/
├── Cargo.toml          # manifeste : métadonnées + dépendances
├── Cargo.lock          # versions exactes résolues (généré pour les binaires)
├── src/
│   └── lib.rs          # code de la bibliothèque
└── tests/
    └── exercises.rs    # tests d'intégration (API publique uniquement)
```

`Cargo.toml` minimal :

```toml
[package]
name = "chapitre_01_installation_et_outillage"
version = "0.1.0"
edition = "2021"

[dependencies]
```

Le nom du crate dans le manifeste utilise des underscores (identifiant Rust),
tandis que le dossier du chapitre utilise des tirets : Cargo convertit
automatiquement l'un en l'autre pour l'instruction `use`.

**Cargo.lock** fige les versions exactes de toute l'arborescence de dépendances
pour les exécutables (reproductibilité). Pour une bibliothèque publiée, Cargo
ignore généralement le lockfile afin de laisser les consommateurs résoudre les
versions. Ici, il n'y a aucune dépendance externe : `std` suffit amplement.

## 3. Les commandes essentielles

| Commande | Rôle | Go | npm / Node | Maven | pip | Composer |
|---|---|---|---|---|---|---|
| `cargo new` | créer un projet | `go mod init` | `npm init` | `mvn archetype:generate` | `venv` + projet | `composer init` |
| `cargo build` | compiler (debug) | `go build` | — (JS interprété) | `mvn compile` | — | — |
| `cargo build --release` | compiler optimisé | `go build -ldflags="-s -w"` | `npm run build` | `mvn package -DskipTests` | — | — |
| `cargo check` | analyser sans générer le binaire | `go vet` / `go build` | `tsc --noEmit` | `mvn compile` | `mypy` | `php -l` |
| `cargo run` | compiler puis exécuter | `go run .` | `npm start` | `mvn exec:java` | `python -m ...` | `php ...` |
| `cargo test` | compiler et lancer les tests | `go test ./...` | `npm test` | `mvn test` | `pytest` | `phpunit` |
| `cargo fmt` | formater le code | `gofmt` | `prettier` | `spotless` | `black` / `ruff format` | `php-cs-fixer` |
| `cargo clippy` | linter idiomatique | `go vet` / `staticcheck` | `eslint` | `checkstyle` / `pmd` | `ruff` | `phpstan` / `psalm` |
| `cargo add <crate>` | ajouter une dépendance | `go get` | `npm install` | `<dependency>` dans `pom.xml` | `pip install` | `composer require` |
| `cargo doc --open` | générer la doc depuis `///` | `go doc` / `pkg.go.dev` | `typedoc` | `mvn javadoc:javadoc` | `pydoc` | `phpdoc` |

`cargo check` est très rapide et suffit pendant l'écriture ; `cargo test --no-run`
vérifie que les tests **compilent** sans les exécuter (pratique avec les stubs
`todo!()` de ce cours). `cargo clippy --all-targets -- -D warnings` transforme
tout avertissement en erreur : c'est le standard de vérification du cours.

## 4. crates.io et semver

**crates.io** est le registre central des bibliothèques Rust (`crate` = paquet,
bibliothèque ou binaire). `cargo add serde` ajoute la dernière version compatible
dans `[dependencies]` et met à jour `Cargo.lock`.

Les versions suivent **semver** `MAJOR.MINOR.PATCH` :

- `MAJOR` : changement incompatible ;
- `MINOR` : nouvelle fonctionnalité rétrocompatible ;
- `PATCH` : correction de bug rétrocompatible.

Dans `Cargo.toml`, `"1.4.2"` signifie « >= 1.4.2, < 2.0.0 » (caret implicite).
`1.4` signifie « >= 1.4.0, < 2.0.0 ». Le compilateur vérifie les traits et les
types à la compilation, ce qui rend les montées de version majors très visibles.

## 5. Panorama de l'écosystème (pour la fin du cours)

La bibliothèque standard `std` fournit les collections, les fichiers, les
threads, les réseaux bas niveau, mais **pas** de runtime async ni de framework
HTTP. Pour construire notre API REST (partie 4), nous utiliserons :

| Crate | Rôle | Analogie |
|---|---|---|
| **Tokio** | Runtime async : planifie les tâches `async` sur un pool de threads, fournit timers, TCP, canaux | Scheduler Go, event loop Node.js |
| **Axum** | Framework HTTP construit sur Tokio + Tower, routage par types et extracteurs | Gin/Echo (Go), Spring (Java/Kotlin), Express (JS), Laravel (PHP) |
| **Actix-web** | Autre framework HTTP très performant, acteur-based sur Tokio | Alternatives : Fiber (Go), Ktor (Kotlin) |
| **SQLx** | Pilote SQL async, requêtes vérifiées à la compilation, pooling | `database/sql` + `sqlc` (Go), JDBC + jOOQ (Java), SQLAlchemy (Python), Prisma (JS) |
| **SQLite** | Base de données embarquée dans un fichier, sans serveur | analogue à `modernc.org/sqlite` (Go), `sqlite3` (Python) |

Nous choisirons **Axum + Tokio + SQLx + SQLite** : une stack compacte, typée,
sans service externe à installer, qui montre concrètement comment Rust gère
l'asynchonisme et les erreurs en production. `serde` (JSON), `tracing`
(logging structuré), `tower-http` (middlewares) et `reqwest` (client HTTP)
viendront compléter la stack.

## 6. Chaînes de caractères en Rust (pour les exercices)

Deux types principaux :

- `&str` : une **vue** immuable sur du texte UTF-8 (comme `string` en Go ou
  `const char*` + longueur en C++) ;
- `String` : un tampon UTF-8 possédé, extensible (comme `std::string` en C++,
  `StringBuilder` en Java/Kotlin, `str` en Python, `String` en JS).

Point capital : `s.len()` renvoie un nombre **d'octets**, pas de caractères.
En UTF-8, `"é"` occupe 2 octets et `"🦀"` 4 octets. Pour compter des caractères
Unicode (scalaires), il faut itérer sur les caractères et non sur les octets.
Les API de la bibliothèque standard relatives aux lignes traitent `\n` et
`\r\n` comme séparateurs et ne produisent pas de ligne vide supplémentaire
après un séparateur final. La découpe en mots s'appuie sur la catégorie
Unicode « whitespace » (espace, tabulation, retours à la ligne, espaces
insécables, etc.).

## 7. Pièges classiques

1. **Confondre octets et caractères** : en Go `len("é") == 2`, en JS
   `"é".length === 1` (unités UTF-16, mais les emojis comptent pour 2), en Rust
   `"é".len() == 2`. Pour les caracteres Unicode, passer par une itération de
   caractères.
2. **Le newline final** : `"a\n"` et `"a"` ont le même nombre de lignes ; les
   méthodes de découpe en lignes ne créent pas une ligne vide fantôme.
3. **CRLF Windows** : `"a\r\nb"` doit être traité comme deux lignes, sans `\r`
   collé au contenu.
4. **Accents décomposés** : `"é"` précomposé est 1 caractère ; `"e"` + accent
   combinant est 2 caractères. Rust compte des scalaires Unicode, pas des
   grapheèmes (un emoji avec modificateur ou séquence ZWJ peut être plusieurs
   scalaires).
5. **`todo!()`** : cette macro **compile** sans erreur (le type de retour est
   `!`, qui se convertit en n'importe quel type) mais **panique** à l'exécution.
   C'est pour cela que `cargo test --no-run` passe alors que `cargo test`
   échoue tant que l'exercice n'est pas résolu.
6. **Édition 2021** : spécifiez toujours `edition = "2021"` ; elle change
   notamment la portée des closures et le comportement de l'itération sur les
   tableaux.

## 8. Exercices

Complétez uniquement `src/lib.rs` en remplaçant chaque `todo!()` par votre
implémentation. Aucune dépendance externe n'est autorisée.

### Exercice 1 — `line_count`

```rust
pub fn line_count(s: &str) -> usize
```

- `0` pour `""` ; sinon le nombre de lignes (séparateurs `\n` ou `\r\n`).
- Un séparateur final ne crée pas de ligne supplémentaire ; `"\n"` vaut `1`.

### Exercice 2 — `word_count`

```rust
pub fn word_count(s: &str) -> usize
```

- Mots = suites maximales de caractères non-whitespace (Unicode).
- Séparateurs consécutifs fusionnés, séparateurs de début/fin ignorés.

### Exercice 3 — `char_count`

```rust
pub fn char_count(s: &str) -> usize
```

- Nombre de caractères Unicode (scalaires), **pas** d'octets.
- `"é"` = 1, `"🦀"` = 1, `""` = 0, `"e\u{301}"` = 2.

### Exercice 4 — `summary`

```rust
pub fn summary(s: &str) -> String
```

- Retourne exactement `"{lines} lignes, {words} mots, {chars} caracteres"`,
  avec les résultats des trois fonctions précédentes.
- Exemple : `summary("")` → `"0 lignes, 0 mots, 0 caracteres"`.
- Aucun accent sur `caracteres`, un espace entre chaque champ.

## 9. Vérifier le chapitre

Depuis `chapitre-01-installation-et-outillage` :

```powershell
.\verify.ps1
```

Le script lance `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test` (tests visibles) puis les tests cachés de `checks/hidden/`.
Lancez `cargo fmt` pour corriger le formatage avant de revérifier.
