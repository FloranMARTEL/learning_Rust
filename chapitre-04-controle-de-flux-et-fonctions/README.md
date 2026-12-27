# Chapitre 4 — Contrôle de flux & fonctions

Après les types et la mutabilité, il faut savoir orchestrer les décisions et
découper le code. Rust se distingue ici par un point majeur : **presque tout est
une expression**, y compris `if` et `match`. Ce chapitre introduit également les
fonctions, les boucles, les étiquettes, `dbg!` et le formatage.

## 1. `if` est une expression

En C, C++, Java, Go, JS ou PHP, `if` est une instruction : on ne peut pas
l'affecter à une variable. En Rust, `if` **renvoie une valeur** :

```rust
let etiquette = if temperature > 30 {
    "chaud"
} else {
    "frais"
};
```

Trois règles à retenir :

1. La condition est un `bool` strict : `if 1 { ... }` ne compile pas (contrairement
   à C, JS ou Python). Pas de truthiness.
2. Toutes les branches doivent retourner le **même type**.
3. Sans `else`, le type de l'expression est `()` (unité).

Comparaisons avec les langages connus :

| Langage | `if` comme expression | Condition | Opérateur ternaire |
|---|---|---|---|
| Rust | oui (`if … else …`) | `bool` strict | non, `if/else` suffit |
| Go / C / C++ | non |bool/entier (C/C++) | `cond ? a : b` (C/C++/JS/Java/PHP) |
| Kotlin | oui | `Boolean` | non |
| Python | non (`a if c else b`) | truthiness | `a if c else b` |
| Java / JS / PHP | non | bool / truthiness | `cond ? a : b` |

`else if` s'enchaîne naturellement ; pour beaucoup de cas, `match` sera plus
clair et surtout **exhaustif** :

```rust
let categorie = if n == 0 {
    "zero"
} else if n < 0 {
    "negatif"
} else {
    "positif"
};
```

## 2. `match` : exhaustive par construction

`match` compare une valeur à des **motifs** (_patterns_) :

```rust
match code {
    0 => "ok",
    1 => "retry",
    _ => "erreur",
}
```

- `_` est le joker (« tout le reste »). Omettre le joker sur un type qui a
  finiment de valeurs (ex. `bool`, `Option<T>`, un `enum`…) provoque une
  **erreur de compilation**, pas un comportement indéfini à l'exécution. C'est
  l'équivalent compile-time d'un `switch` exhaustif de Kotlin ou d'un `sealed
  class` exhaustif, mais obligatoire.
- Chaque bras doit produire le même type ; les bras peuvent aussi contenir un
  bloc avec plusieurs instructions.
- On peut grouper des motifs avec `|` : `1 | 2 => ...`, ou utiliser des
  intervalles `1..=5 => ...`.
- `match` est une expression : on peut l'affecter, le retourner, l'utiliser
  dans un `format!`.

Analogie : `switch` en Go/C/Java/JS/PHP, mais avec vérification d'exhaustivité
et sans « fall-through » implicite.

## 3. Boucles : `loop`, `while`, `for`

Rust possède trois boucles :

```rust
loop {
    // tourne jusqu'à `break`
}

let mut i = 0;
while i < 10 {
    i += 1;
}

for i in 0..10 {
    // 0, 1, ..., 9 (intervalle demi-ouvert)
}
```

- `0..10` est un `Range` (exclut 10), `0..=10` est un `RangeInclusive`
  (inclut 10). Cela rappelle `range(10)` en Python, mais avec des bornes
  typées et sans allocation.
- `for` itère sur tout type implémentant `IntoIterator` : intervalles, `&Vec`,
  `&[T]`, `&str` (avec `.chars()`), `HashMap`, etc. Pas de `for (i = 0; i < n;
  i++)` à la C : la boucle `for` est une boucle « pour chaque élément ».
- `loop` est souvent utilisé pour une boucle infinie dont on sort avec `break`,
  ou pour réessayer une opération. Son type est `!` (jamais) si aucun `break`
  ne l'interrompt, donc `let x = loop { break 42; };` est valide : **`break
  valeur`** renvoie une valeur depuis la boucle.

`continue` passe à l'itération suivante. `break` et `continue` agissent sur la
boucle **la plus interne**, sauf si on utilise une étiquette :

```rust
'outer: for a in 0..5 {
    for b in 0..5 {
        if a + b > 6 {
            continue 'outer;
        }
        if a == 3 {
            break 'outer;
        }
    }
}
```

Les étiquettes portent le préfixe `'`, comme les lifetimes (chapitre 6), mais
vivent dans un espace de noms distinct. On retrouve `label:` en Go et en Java,
mais Rust permet aussi `break 'outer valeur` pour renvoyer une valeur hors
d'une boucle étiquetée.

> Piège : en Rust, `for i in 0..=u32::MAX` est valide, mais une boucle qui
> déborde d'un entier en `debug` panique. Pour un compte à rebours jusqu'à 0
> inclus, on préférera un itérateur dédié (voir chapitre 8) plutôt qu'un
> `while` qui décrémente un `u32`.

## 4. Fonctions

```rust
fn ajouter_un(a: i32) -> i32 {
    a + 1
}

fn rien() {}
```

- Les noms de fonctions et variables sont en `snake_case` (contrairement au
  `camelCase` de Java/JS/PHP/Kotlin ou au style libre de C/C++).
- Les types des paramètres sont **obligatoires** ; le type de retour est
  déclaré après `->` et peut être omis quand il est `()`.
- **Retour implicite** : la dernière expression d'un bloc, **sans point-virgule**,
  est la valeur de retour. Avec un `;`, l'expression devient une instruction de
  type `()` :

```rust
fn f() -> i32 {
    42      // retourne 42
}

fn g() -> i32 {
    42;     // erreur : retourne ()
}
```

- `return valeur;` existe et permet de sortir anticiperment (très utile dans
  une branche de `match` ou après une validation). Le `return` nu équivaut à
  `return ();`.
- Le type `()` (« unit ») joue le rôle de `void` en C/Go/Java, mais c'est un
  vrai type de valeur : on peut le stocker, le comparer, le retourner.
- `!` (never) est le type d'une expression qui ne revient jamais : `todo!()`,
  `panic!()`, `loop {}` sans `break`. Comme `!` se convertit en n'importe quel
  type, `todo!()` compile dans une fonction de n'importe quelle signature —
  mais panique à l'exécution.

> Piège classique pour les venant de Kotlin ou JS : une fonction sans `->`
> ne retourne **pas** la dernière expression, elle retourne `()`. Pour
> retourner une valeur il faut la déclarer `-> T` **et** omettre le `;` final.

## 5. `dbg!` et macros de formatage

`dbg!` est une macro de débogage qui affiche l'expression **et sa valeur** avec
le fichier et le numéro de ligne, puis **retourne la valeur** (on peut donc
l'insérer dans une expression) :

```rust
let x = dbg!(21 * 2); // affiche [src/lib.rs:12] 21 * 2 = 42, puis x = 42
```

Contrairement au `println!` de C (`printf`) ou Python (`print`), `println!`,
`format!`, `print!` et `eprintln!` sont des **macros** vérifiées à la
compilation : le nombre et le type des arguments sont contrôlés par `rustc`.

| Spécificateur | Rôle | Exemple |
|---|---|---|
| `{}` | `Display` (affichage lisible) | `format!("{}", 42)` → `"42"` |
| `{:?}` | `Debug` (représentation technique, dérivable) | `format!("{:?}", vec![1, 2])` → `"[1, 2]"` |
| `{:#?}` | `Debug` joliment indenté | utile pour les structs |
| `{:.2}` | 2 décimales pour un flottant | `format!("{:.2}", 3.14159)` → `"3.14"` |
| `{:>5}`, `{:0>5}` | largeur / padding | `format!("{:05}", 7)` → `"00007"` |
| `{name}` | argument nommé | `format!("{nom} a {age} ans")` |

`{:?}` nécessite que le type implémente `Debug` (via `#[derive(Debug)]` pour
les types définis localement), alors que `{}` nécessite `Display`. C'est une
différence avec Python (`str()` / `repr()`) ou Java (`toString()`), où un seul
mécanisme domine.

## 6. Pièges à éviter

1. **Oublier le `-> T`** : la fonction retourne silencieusement `()`.
2. **Point-virgule final** : `x + 1;` dans une fonction `-> i32` ne compile pas.
3. **Branches de `if` de types différents** : `if c { 1 } else { "un" }` est
   refusé ; convertir explicitement.
4. **Condition non booléenne** : `if s.len()` ne compile pas, il faut
   `if s.len() > 0` (ou `!s.is_empty()`).
5. **Confondre `0..n` et `0..=n`** : le premier exclut `n`, le second l'inclut.
6. **`break` sans valeur dans `loop`** : `let x = loop { break; };` donne `()`,
   pas un entier ; utiliser `break valeur;`.
7. **`assert!` et panique** : `assert!(min <= max)` est un contrat explicite qui
   panique dès que l'invariant est violé ; ce n'est pas une gestion d'erreur
   (voir chapitre 11 pour `Result`).

## 7. Exercices

Implémentez chaque fonction dans `src/lib.rs` en remplaçant `todo!()`.
Std uniquement, aucune dépendance externe. Les tests visibles
(`tests/exercises.rs`) et cachés (`checks/hidden/extra.rs`) sont la
spécification exécutable : ils compilent avec `todo!()` et échouent à
l'exécution tant que l'exercice n'est pas terminé.

### Exercice 1 — `fizzbuzz`

```rust
pub fn fizzbuzz(n: u32) -> String
```

Retourne :

- `"fizzbuzz"` si `n` est divisible par 15 ;
- `"fizz"` si `n` est divisible par 3 ;
- `"buzz"` si `n` est divisible par 5 ;
- `n.to_string()` sinon.

Cas limites : `0` → `"0"`, `15` → `"fizzbuzz"`, `30` → `"fizzbuzz"`,
`u32::MAX` → `u32::MAX.to_string()`.

> Précision de contrat : les règles de divisibilité s'appliquent pour `n > 0` ;
> `n == 0` est traité comme un nombre ordinaire et retourne `"0"`.

### Exercice 2 — `clamp`

```rust
pub fn clamp(value: i32, min: i32, max: i32) -> i32
```

`assert!(min <= max)` puis retourne `min` si `value < min`, `max` si
`value > max`, sinon `value`. Cas limites : `min == max`, `i32::MIN`,
`i32::MAX`, `min > max` (panique attendue).

### Exercice 3 — `fibonacci`

```rust
pub fn fibonacci(n: u32) -> u64
```

`f(0) = 0`, `f(1) = 1`, `f(n) = f(n - 1) + f(n - 2)` en utilisant
`saturating_add` à chaque addition. Ainsi `fibonacci(93) =
12_200_160_415_121_876_738` et `fibonacci(n) == u64::MAX` pour tout
`n >= 94` : aucune panique par débordement.

### Exercice 4 — `sum_even_below`

```rust
pub fn sum_even_below(limit: u32) -> u64
```

Somme des entiers pairs **strictement inférieurs** à `limit`, retournée en
`u64`. `limit == 0` ou `1` → `0` ; `limit == 10` → `20` ; `limit == 100` →
`2450`.

### Exercice 5 — `first_word`

```rust
pub fn first_word(s: &str) -> &str
```

Préfixe de `s` avant le **premier** caractère whitespace
(`char::is_whitespace` : espace, `\n`, `\t`, `\r`, espace insécable…), ou la
chaîne entière s'il n'y en a aucun. Si `s` est vide ou commence par un
whitespace, retourner `""`. La valeur retournée emprunte `s` : aucun
`String` n'est alloué (le borrowing est approfondi au chapitre 5).

## 8. Vérifier le chapitre

Depuis `chapitre-04-controle-de-flux-et-fonctions` :

```powershell
.\verify.ps1
```

Le script contrôle `cargo fmt --check`, `cargo clippy --all-targets -- -D
warnings`, les tests visibles puis les tests cachés. Il échoue volontairement
tant que des `todo!()` restent : c'est le signal que le travail n'est pas terminé.
