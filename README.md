# Apprendre Rust de zéro → API REST

Cours complet en **28 chapitres**, écrit pour un développeur déjà à l'aise en Go, C, C++, Java, Kotlin, Python, JS et PHP, mais qui démarre Rust de zéro.

## Règles du cours

- **Aucun corrigé n'est fourni.** Chaque exercice propose un contrat précis (signatures + comportement attendu) et des **tests exécutables** qui servent de spécification.
- Chaque chapitre contient :
  - `README.md` : le cours, les exercices et les commandes de vérification
  - `src/lib.rs` (ou `src/main.rs`) : squelette à compléter (`todo!()`)
  - `tests/*.rs` : tests visibles (`cargo test`)
  - `checks/hidden/*.rs` : tests cachés de cas limites, injectés uniquement par `verify.ps1`
  - `verify.ps1` : vérification complète (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, tests cachés)
- À la fin de **chaque partie**, un chapitre de **bilan** reprend les notions, propose une checklist, un quiz et un mini-projet de consolidation, puis relance les vérifications de toute la partie.

## Prérequis

Installer Rust via [rustup](https://rustup.rs) (détaillé au chapitre 1), puis un éditeur avec `rust-analyzer` (VS Code, IntelliJ RustRover, Neovim…).

## Vérifier un chapitre

Depuis le dossier du chapitre :

```powershell
.\verify.ps1
```

Toutes les vérifications doivent passer sans erreur ni warning. `cargo test` échoue tant que des `todo!()` subsistent : c'est le signal que l'exercice n'est pas terminé.

## Vérifier tout le cours

Depuis la racine :

```powershell
.\scripts\verify-all.ps1
```

## Programme

### Partie 0 — Démarrage
| # | Chapitre |
|---|---|
| 1 | Installation & outillage |
| 2 | Variables, types primitifs & mutabilité |
| 3 | **Bilan Partie 0** |

### Partie 1 — Les fondations
| # | Chapitre |
|---|---|
| 4 | Contrôle de flux & fonctions |
| 5 | Ownership, borrowing & move |
| 6 | Lifetimes |
| 7 | Structs, enums & pattern matching |
| 8 | Collections & itérateurs |
| 9 | **Bilan Partie 1** |

### Partie 2 — Abstraction & robustesse
| # | Chapitre |
|---|---|
| 10 | Traits & génériques |
| 11 | Gestion des erreurs |
| 12 | Modules, crates, workspaces & visibilité |
| 13 | Tests, formatage & clippy |
| 14 | **Bilan Partie 2** |

### Partie 3 — Idiomes avancés
| # | Chapitre |
|---|---|
| 15 | Smart pointers & interior mutabilité |
| 16 | Closures & itérateurs avancés |
| 17 | Concurrency `std::thread` |
| 18 | Async Rust & Tokio |
| 19 | Bas niveau & macros *(optionnel)* |
| 20 | **Bilan Partie 3** |

### Partie 4 — De zéro à l'API REST
| # | Chapitre |
|---|---|
| 21 | HTTP & JSON (`serde`) |
| 22 | Axum |
| 23 | SQLx + SQLite |
| 24 | Architecture API |
| 25 | Authentification & sécurité |
| 26 | Tests E2E, CI & déploiement |
| 27 | Projet final (capstone) |
| 28 | **Bilan Partie 4 / Bilan global** |

## Stack de l'API finale

- **Tokio** : runtime async (exécute les tâches non bloquantes ; équivalent conceptuel du scheduler Go / event loop Node)
- **Axum** : framework HTTP sur Tokio + Tower (équivalent de Gin/Echo, Spring, Express)
- **SQLx** : accès SQL async, requêtes vérifiées à la compilation
- **SQLite** : base embarquée en un fichier, sans serveur à installer
- `serde`, `tracing`, `tower-http`, `argon2`, `jsonwebtoken`, `utoipa`, `reqwest`
