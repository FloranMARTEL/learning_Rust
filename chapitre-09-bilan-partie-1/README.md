# Chapitre 9 — Bilan Partie 1

Ce chapitre consolide les chapitres 4 à 8 : contrôle de flux, ownership et
borrowing, lifetimes, structs/enums/pattern matching, collections et
itérateurs. Vous y trouverez une synthèse, une checklist, un **quiz de 6
questions sans corrigé** et un mini-projet « analyseur de logs » qui réunit
toutes ces notions.

## 1. Synthèse de la Partie 1

| Notion | Chapitre | À retenir |
|---|---|---|
| `if` / `match` comme expressions | 4 | toutes les branches retournent le même type ; `match` est exhaustif |
| Boucles | 4 | `loop`, `while`, `for` ; `break valeur`, `continue 'outer` |
| Retour implicite | 4 | dernière expression sans `;` ; `return` pour sortir tôt ; `()` = unité |
| `dbg!` / formatage | 4 | `dbg!` affiche et retourne la valeur ; `{:?}` = `Debug`, `{:.2}` = 2 décimales |
| Pile / tas | 5 | `String`/`Vec` = descripteur sur la pile + octets sur le tas |
| 3 règles d'ownership | 5 | un seul propriétaire, une seule propriété à la fois, `Drop` à la sortie de portée |
| `move` | 5 | transfert sans copie du tas ; la source devient inutilisable (`E0382`) |
| `Copy` vs `Clone` | 5 | copie implicite triviale vs `.clone()` explicite (potentiellement cher) |
| `&T` / `&mut T` | 5 | partage en lecture ou exclusion en écriture, jamais les deux (NLL) |
| Slices | 5 | `&str` / `&[T]` = pointeur + longueur, vue empruntée |
| Lifetimes `'a` | 6 | relation de durée de vie vérifiée à la compilation, sans GC |
| Élision | 6 | 1 entrée référencée → sortie hérite de sa lifetime ; `&self` → sortie hérite de `self` |
| `'static` | 6 | valide pour tout le programme (littéraux, types possédés sans référence) |
| `String` vs `&str` | 6 | posséder vs emprunter ; retour construit → `String`, vue → `&'a str` |
| `struct` / `enum` | 7 | produits (champs) vs sommes (variantes avec données) |
| `Option<T>` / `Result<T, E>` | 7 | absence / erreur encodée dans le type, jamais `null` |
| Destructuration | 7 | `match` exhaustif, `_`, `if let`, `let else`, `matches!` |
| `impl` & méthodes | 7 | `&self` / `&mut self` / `self`, fonctions associées `Type::new()` |
| `Vec`, `HashMap`, `HashSet` | 8 | `HashMap` non ordonné (SipHash), `BTreeMap` trié, `VecDeque` double file |
| UTF-8 | 8 | `len()` = octets ; `s[i]` interdit ; `chars()`, `char_indices()`, `get(..)` |
| Itérateurs | 8 | paresseux : `map`, `filter`, `fold`, `collect` ; `iter`/`iter_mut`/`into_iter` |
| `Iterator::next` | 8 | une seule méthode + `type Item` donne accès à tous les adaptateurs |

### Le fil rouge : propriété → durée de vie → API

1. **Qui possède ?** (`String`, `Vec`, `struct`…) détermine qui libère et quand.
2. **Qui emprunte ?** (`&T`, `&mut T`, `&str`, `&[T]`) détermine ce qui reste
   utilisable après un appel.
3. **Combien de temps ?** (lifetimes `'a`) est déduit dans la plupart des cas
   (élision, NLL) et annoté quand une fonction retourne une référence issue de
   plusieurs entrées.
4. **Quel type pour l'API ?** `&str`/`&[T]` en entrée pour lire, `String`/`Vec`
   en sortie pour posséder, `enum` pour représenter un état, itérateur pour
   une suite paresseuse.

## 2. Checklist d'auto-évaluation

Cochez chaque point que vous savez expliquer **sans regarder le cours** :

- [ ] Je sais pourquoi `if` et `match` sont des expressions et ce que vaut une branche sans `else`.
- [ ] Je sais utiliser `break valeur` et une étiquette `'outer` pour sortir d'une boucle imbriquée.
- [ ] Je sais expliquer la différence entre retour implicite, `return` et `()`.
- [ ] Je sais lire `{:?}`, `{:.2}` et `dbg!` sans confondre `Debug` et `Display`.
- [ ] Je peux expliquer les 3 règles de l'ownership et ce qu'est un `move`.
- [ ] Je sais quand une variable est `Copy`, quand il faut `.clone()`, et pourquoi `clone()` n'est pas gratuit.
- [ ] Je sais pourquoi `&T` et `&mut T` sont mutuellement exclusifs et ce que change NLL.
- [ ] Je sais lire `E0382`, `E0502`, `E0499`, `E0515` et `E0597`.
- [ ] Je sais expliquer pourquoi `&str` est une vue UTF-8 et ce qu'est une frontière de caractère.
- [ ] Je sais annoter `'a` sur une fonction, un struct et un `impl`, et expliquer l'élision.
- [ ] Je sais quand retourner `String` plutôt que `&'a str`, et ce que signifie `'static`.
- [ ] Je sais modéliser un état avec `enum`, le déstructurer avec `match`, `if let` et `let else`.
- [ ] Je sais expliquer la différence entre `iter()`, `iter_mut()` et `into_iter()`.
- [ ] Je sais pourquoi l'ordre d'un `HashMap` n'est pas garanti et quand utiliser `BTreeMap`.
- [ ] Je sais écrire un `impl Iterator` avec `type Item` et `next`.

## 3. Quiz (6 questions, sans corrigé)

Répondez mentalement ou sur papier, puis vérifiez vos réponses avec vos
implémentations et les tests. **Aucun corrigé n'est fourni.**

1. Pourquoi `let a = String::from("x"); let b = a;` empêche-t-il d'utiliser `a`,
   alors que `let x = 5; let y = x;` laisse `x` utilisable ? Que se passerait-il
   en C++ et en Go ?
2. Quel emprunt est refusé par le compilateur : deux `&s` simultanés, un `&s`
   puis `s.push('!')` après la dernière lecture de `s`, ou `&s` et `&mut s`
   utilisés ensemble ? Pourquoi NLL change-t-il la réponse ?
3. Pourquoi `fn f(x: &str, y: &str) -> &str` ne compile-t-il pas, alors que
   `fn g(s: &str) -> &str` compile ? Quelle est la règle de la plus courte durée ?
4. En quoi `common_prefix("é", "è")` diffère-t-il d'un simple préfixe commun
   d'octets ? Quelle erreur se produirait si l'on découpait à l'octet 1 ?
5. Pourquoi `match` sur un `enum` sans joker `_` est-il une garantie de
   maintenance, et comment `let else` évite-t-il un `unwrap()` ?
6. Pourquoi `for x in v` rend-il `v` inutilisable alors que `for x in &v` le
   laisse intact ? Comment cela se relie-t-il à `into_iter()` et `iter()` ?

## 4. Mini-projet — « Analyseur de logs »

Vous allez réunir les notions des chapitres 4 à 8 dans un unique module
`src/lib.rs`. Toutes les fonctions et les deux types sont **publiques**, afin
que les tests d'intégration puissent les appeler depuis `tests/`.

### 4.1 Types

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub level: Level,
    pub message: String,
}
```

`Level` est `Copy` (variantes sans donnée) ; `LogEntry` possède une `String`
et n'est donc pas `Copy`, mais `Clone`.

### 4.2 Exercice 1 — `parse_line`

```rust
pub fn parse_line(line: &str) -> Option<LogEntry>
```

Formats acceptés **exactement** : `"INFO: msg"`, `"WARN: msg"`, `"ERROR: msg"`
(préfixe sensible à la casse, suivi de `": "`). Le `message` est toute la
partie après `": "`, sans trim supplémentaire (les `": "` internes sont
conservés). Retourne `None` si le préfixe est autre, si `": "` est absent, ou
si le message est vide (`""`). Un message composé uniquement d'espaces n'est
pas vide.

Exemples :

- `"INFO: demarrage"` → `Some(LogEntry { level: Level::Info, message: "demarrage".into() })`
- `"ERROR: code: 500"` → message `"code: 500"`
- `"INFO: "` → `None`
- `"info: msg"`, `"DEBUG: msg"`, `"INFO:msg"` → `None`

### 4.3 Exercice 2 — `count_by_level`

```rust
pub fn count_by_level(lines: &[&str]) -> (usize, usize, usize)
```

Retourne `(info, warn, error)` en comptant uniquement les lignes valides
(acceptées par `parse_line`). Slice vide → `(0, 0, 0)`.

### 4.4 Exercice 3 — `error_messages`

```rust
pub fn error_messages(lines: &[&str]) -> Vec<String>
```

Messages des lignes `ERROR` valides, dans leur ordre d'apparition ; lignes
invalides et autres niveaux ignorés.

### 4.5 Exercice 4 — `levels_summary`

```rust
pub fn levels_summary(lines: &[&str]) -> String
```

Retourne exactement `"INFO={i} WARN={w} ERROR={e}"` avec les comptes de
`count_by_level` ; slice vide → `"INFO=0 WARN=0 ERROR=0"`.

### 4.6 Cas limites couverts par les tests

- slice vide, lignes vides, uniquement des lignes invalides ;
- casse du préfixe, absent ou erroné, `": "` collé ou espacé avant `:` ;
- message vide vs message fait d'espaces, `": "` supplémentaires dans le message ;
- accents et emoji dans le message, `\n` final conservé dans le message ;
- ordre des messages `ERROR`, cohérence entre `count_by_level` et `levels_summary`.

## 5. Vérification

Depuis `chapitre-09-bilan-partie-1` :

```powershell
.\verify.ps1
```

Une fois les **six chapitres** terminés, validez toute la Partie 1 depuis la
racine du cours :

```powershell
.\scripts\verify-partie-1.ps1
```

Ce script exécute `verify.ps1` de chaque chapitre et affiche
`PARTIE 1 VALIDEE` si tout passe sans erreur ni warning.
