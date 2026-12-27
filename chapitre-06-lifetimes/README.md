# Chapitre 6 — Lifetimes

Les lifetimes sont la conséquence directe de l'absence de garbage collector :
le compilateur doit **prouver** que chaque référence pointe vers une valeur
encore vivante. Ce chapitre explique la notation `'a`, l'élision, les
structures et implémentations paramétrées par lifetime, `'static`, et les cas
où il faut posséder plutôt qu'emprunter.

## 1. Pourquoi des lifetimes ?

En Go, Java, Python, JS ou PHP, un objet reste en mémoire tant qu'une
référence y accède : le GC le vérifie à l'exécution. En C/C++, rien ne le
vérifie : retourner une référence vers une variable locale compile et provoque
un *use-after-free*. Rust prend une troisième voie : **le compilateur vérifie
la durée de validité de chaque référence avant de générer le code**.

```rust
fn retourne_ref() -> &String {   // ERREUR E0106 : missing lifetime specifier
    let s = String::from("local");
    &s
}
```

Deux problèmes à la fois : le compilateur ne sait pas de quelle entrée dépend
le retour (il n'y a aucune entrée), et `s` sera détruite avant l'appelant.
Une lifetime est un **nom logique de portée** qui permet d'exprimer : « cette
référence est valide au moins aussi longtemps que telle autre ».

> Une lifetime **ne prolonge pas** la durée de vie d'une valeur : elle décrit
> une relation entre durées de vie existantes, vérifiée statiquement. Le
> compilateur ne rallonge jamais une variable pour plaire au code.

## 2. Notation `'a` et règle de la plus courte durée

```rust
fn plus_long<'a>(x: &'a str, y: &'a str) -> &'a str {
    // ...
}
```

Lecture : « il existe une portée `'a` telle que `x` et `y` soient tous deux
valides pendant `'a`, et la valeur retournée est valide pendant `'a` ».

En pratique, `'a` est **la plus courte** des deux portées des arguments
(l'intersection). L'appelant doit donc s'assurer que la valeur retournée n'est
pas utilisée au-delà de ce minimum :

```rust
let resultat;
{
    let court = String::from("ab");
    let long = String::from("abcdef");
    resultat = plus_long(&court, &long); // 'a = portée de `court`
}
// println!("{resultat}"); // ERREUR E0597 : `court` n'est plus vivante
```

Le paramètre `<'a>` est une **déclaration générique de durée de vie** ; on le
place juste après le nom de la fonction, comme `<T>` pour un type générique
(chapitre 10). Un même `'a` sur deux références ne signifie pas qu'elles ont la
même portée exacte : cela signifie qu'elles partagent une portée pendant
laquelle toutes deux sont valides.

## 3. Élision : quand les lifetimes sont implicites

Écrire `'a` partout serait verbeux. Rust applique trois règles d'**élision**
(inférence des lifetimes) quand aucune n'est explicite :

1. Chaque paramètre référence reçoit sa propre lifetime : `fn f(x: &str, y: &str)` ↔ `fn f<'a, 'b>(x: &'a str, y: &'b str)`.
2. S'il n'y a **qu'un seul** paramètre référence, sa lifetime est attribuée à
   toutes les références de sortie : `fn premier(s: &str) -> &str` ↔ `fn premier<'a>(s: &'a str) -> &'a str`.
3. S'il y a `&self` ou `&mut self`, la lifetime de `self` est attribuée à
   toutes les références de sortie (règle la plus utile sur les méthodes).

Dès qu'une fonction prend **deux références** et en retourne une, l'élision
ne peut pas deviner laquelle des deux est retournée : l'annotation `'a` devient
obligatoire (E0106). C'est exactement le cas de `longest`.

> Pour `first_or_empty(s: &str) -> &str`, l'élision suffit : une seule entrée
> référencée. Le littéral `""` que l'on peut retourner est de type `&'static str`,
> qui est valide pour n'importe quelle durée `'a` (covariance).

## 4. Lifetimes sur les structs et les `impl`

Une structure qui **emprunte** doit annoter la durée de cet emprunt :

```rust
#[derive(Debug, Clone, PartialEq)]
struct Extrait<'a> {
    texte: &'a str,
    debut: usize,
}
```

Toute instance ne peut vivre plus longtemps que la chaîne `texte` qu'elle
emprunte. Le compilateur vérifie cette contrainte à chaque construction et à
chaque utilisation, exactement comme pour une référence nue.

Sur l'`impl`, on déclare `<'a>` après `impl` :

```rust
impl<'a> Extrait<'a> {
    fn contenu(&self) -> &'a str {
        // ...
    }
}
```

Point subtil : `&self` est un emprunt de la **structure**, dont la durée est
plus courte que `'a`. En annotant le retour `&'a str`, on dit que la chaîne
retournée ne dépend **pas** de l'emprunt de `self`, mais de la chaîne d'origine
`self.texte` (qui, elle, vit `'a`). On peut donc faire :

```rust
let morceau = {
    let ex = Extrait { /* ... */ };
    ex.contenu()   // `ex` est détruite, `morceau` reste valide
};
```

Si le retour avait été `&str` (élision → durée de `&self`), ce code ne
compilerait pas.

## 5. `'static`

`'static` signifie : « valide pour toute la durée du programme ».

- Les littéraux de chaîne `"hello"` sont `&'static str` (stockés dans le
  segment de données du binaire).
- `String::leak` ou `Box::leak` produisent une référence `'static` en
  abandonnant la libération (fuite volontaire, à réserver aux initialisations
  uniques de type `OnceLock`).
- Un type possédé comme `String` ou `Vec<i32>` **n'a pas** de lifetime : il
  possède ses données, donc il peut être `'static` s'il ne contient aucune
  référence non statique.
- `T: 'static` dans une bound générique signifie « `T` ne contient aucune
  référence non statique », pas « `T` vit éternellement ». Une `String` créée
  à l'exécution satisfait `T: 'static` car elle possède ses octets, même si
  elle est détruite une seconde plus tard.

> Piège : écrire `fn f(s: &'static str)` au lieu de `fn f(s: &str)` interdit
> d'appeler `f` avec une `String` construite à l'exécution (`&ma_string` n'est
> pas `'static`). Ne mettre `'static` que lorsque l'API l'exige réellement
> (ex. tâches `thread::spawn` ou constantes).

## 6. `String` vs `&str` : posséder ou emprunter ?

| | `&str` | `String` |
|---|---|---|
| Propriété | empruntée | possédée |
| Taille | 2 mots (ptr + len), pile | 3 mots (ptr + len + cap) + octets sur le tas |
| Allocation | aucune | une (sauf chaîne vide) |
| Mutabilité | non | oui (`push`, `push_str`, `clear`…) |
| Portée | limitée par la durée de la source | indépendante ; détruite avec son propriétaire |
| Usage typique | paramètre de lecture, vue, littéral | retour de fonction, champ de struct possédé, état mutable |

Règle pratique :

- **Fonction qui lit** : prendre `&str` (accepte `"littéral"` et `&String`).
- **Fonction qui retourne une chaîne construite** : retourner `String`.
- **Fonction qui retourne une vue sur un argument** : `&'a str` ou un struct
  `Truc<'a>`.
- **Champ de struct qui doit survivre à la source** : `String`, pas `&str`.
- **Champ de struct qui est une vue temporaire** : `&'a str` + `PhantomData`
  si besoin, ou simpler : emprunter directement là où on utilise la structure.

C'est le contre-pied du Python/JS/Java, où l'on passe et stocke presque
toujours le même type de chaîne : en Rust, le choix du type encode la durée de
vie et la propriété, et le compilateur garantit qu'il est cohérent.

## 7. Pièges classiques

1. **`&'static` par réflexe** : bloque les appels avec des `String` locales.
2. **Lifetimes sur les types possédés** : `struct S<'a> { nom: String }` est
   inutile et déclenche un warning ; une `String` n'emprunte rien.
3. **Annoter tous les paramètres avec le même `'a`** : force toutes les
   références à coexister aussi longtemps que la plus longue sortie ; parfois
   deux lifetimes distinctes `'a`, `'b` sont préférables.
4. **Vouloir « corriger » E0597 en ajoutant `'static`** : une lifetime ne
   prolonge pas une variable ; il faut réorganiser les portées ou posséder
   (`String`).
5. **Couper une `&str` par index d'octets** : utiliser `is_char_boundary` ou
   `char_indices`, sinon panique (cf. `excerpt`).
6. **Confondre `'a` sur une boucle (`'outer:`) et `'a` de lifetime** : même
   syntaxe, deux concepts distincts.

## 8. Exercices

Implémentez chaque fonction/structure dans `src/lib.rs` en remplaçant
`todo!()` (et en complétant le corps de `content`). Std uniquement.

### Exercice 1 — `longest`

```rust
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str
```

Retourne la plus longue des deux chaînes (en **caractères Unicode**), `a` en
cas d'égalité. Aucune allocation.

### Exercice 2 — `Excerpt<'a>`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Excerpt<'a> {
    pub text: &'a str,
    pub start: usize,
}
```

Structure empruntant `text` avec une vue à partir de l'index en octets `start`.
Les derives sont déjà présents dans `src/lib.rs`.

### Exercice 3 — `excerpt`

```rust
pub fn excerpt<'a>(text: &'a str, start: usize) -> Excerpt<'a>
```

`start` est un index en **octets** qui doit être une frontière UTF-8 valide
(`str::is_char_boundary`) ; sinon `panic!`. Retourne
`Excerpt { text, start }`.

### Exercice 4 — `Excerpt::content`

```rust
impl<'a> Excerpt<'a> {
    pub fn content(&self) -> &'a str
}
```

Retourne `&self.text[self.start..]` avec la durée de vie `'a` (indépendante de
l'emprunt de `self`).

### Exercice 5 — `first_or_empty`

```rust
pub fn first_or_empty(s: &str) -> &str
```

Premier mot de `s` (`split_whitespace`, whitespace initiaux ignorés), ou
`""` si `s` est vide ou ne contient que des whitespace. Illustre l'élision de
lifetime et `'static`.

### Exercice 6 — `common_prefix`

```rust
pub fn common_prefix<'a>(a: &'a str, b: &'a str) -> &'a str
```

Plus long préfixe commun, comparé **par caractères Unicode** (attention : un
préfixe commun d'octets peut couper un caractère multi-octets en deux, par
exemple `"é"` / `"è"` partagent l'octet `0xC3` qui n'est pas une frontière
UTF-8). Retourne `""` sans caractère commun.

## 9. Vérifier le chapitre

Depuis `chapitre-06-lifetimes` :

```powershell
.\verify.ps1
```
