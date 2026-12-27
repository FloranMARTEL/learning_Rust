# Chapitre 19 — Bas niveau & macros

Ce chapitre est **optionnel** pour écrire du Rust applicatif, mais il explique
ce qui se passe sous le capot et donne les outils nécessaires à l'interopérabilité
avec C, aux pilotes, aux moteurs de performance et aux bibliothèques système.
Il n'utilise **aucune dépendance externe** : uniquement `std` / `core`.

## 1. `unsafe` : les cinq superstitions

Le mot-clé `unsafe` ne « désactive » pas le compilateur : il autorise **cinq
opérations précises** que le compilateur ne peut pas vérifier seul :

1. Déréférencer un **pointeur brut** (`*const T`, `*mut T`).
2. Appeler une **fonction `unsafe`** (y compris `extern "C"`).
3. Accéder ou modifier un **statique mutable** (`static mut`).
4. Implémenter un **trait `unsafe`** (`Send`, `Sync`, `Allocator`, `GlobalAlloc`…).
5. Accéder à un champ d'une **`union`**.

Tout le reste (arithmétique, emprunts, génériques, `Drop`) reste vérifié normalement
même dans un bloc `unsafe`. En particulier, un `unsafe fn` ne nécessite un bloc
`unsafe` *à l'intérieur* que pour ces cinq opérations.

> Les « 5 superstitions » sont une boutade connue de la communauté : la vraie
> règle est de maintenir les **invariants** documentés dans la section `# Safety`
> de chaque fonction `unsafe`.

## 2. Pointeurs bruts `*const T` / `*mut T`

Contrairement aux références `&T` / `&mut T`, un pointeur brut :

- peut être nul (`std::ptr::null()`) ;
- n'a pas de durée de vie vérifiée ni d'aliasing garanti ;
- ne peut être déréférencé que dans un bloc `unsafe` ;
- ne déréférence pas automatiquement (`*ptr` explicite).

```rust
let arr = [1_i32, 2, 3];
unsafe {
    let p = arr.as_ptr();
    let first = *p;
    let third = *p.add(2);
}
```

`ptr.add(i)` avance de `i * size_of::<T>()` octets : l'appelant doit garantir
que la destination reste dans les limites de l'allocation (`len` éléments
contigus valides), faute de quoi le comportement est indéfini (*UB*), comme en
C/C++.

## 3. `extern "C"`, ABI et `#[no_mangle]`

L'**ABI** (*Application Binary Interface*) définit comment les arguments sont
passés (registres ou pile), comment les valeurs de retour sont produites et
qui nettoie la pile. Rust utilise `extern "Rust"` par défaut, **non garanti
stable** d'une version à l'autre. Pour parler à C (ou à toute bibliothèque
exportant une API C), on utilise `extern "C"`.

- `extern "C" { fn puts(s: *const i8) -> i32; }` : déclarer une fonction
  externe à appeler (appel `unsafe`).
- `#[no_mangle] pub extern "C" fn ffi_add(a: i32, b: i32) -> i32` : exposer une
  fonction Rust sous son nom exact, sans *name mangling*, pour qu'un appelant C
  puisse la lier.

Aucun linker externe n'est requis dans ce chapitre : la fonction est définie en
Rust et testée directement depuis les tests Rust.

> Analogie : `extern "C"` en C++ — mais Rust ne fournit pas d'héritage ni de
> exceptions à travers cette frontière ; une panique qui traverse `extern "C"`
> est un abort (`panic = "abort"` ou `extern "C-unwind"` pour plus de détails).

## 4. `#[repr(C)]` vs `#[repr(Rust)]`

Par défaut, `#[repr(Rust)]` laisse le compilateur **réorganiser les champs**
pour minimiser le padding (et optimiser la taille). Avec `#[repr(C)]`, la
disposition suit exactement les règles du compilateur C de la plateforme :
les champs sont dans l'ordre déclaré, chacun aligné à son propre alignement,
et la structure entière est alignée au maximum des alignements de ses champs.

```rust
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    pub a: u8,
    pub b: u32,
}
```

Sur une cible x86_64 typique : `a` à l'octet 0, 3 octets de padding, `b` aux
octets 4..8, donc `size_of::<Pair>() == 8` et `align_of::<Pair>() == 4`.
Sans `#[repr(C)]`, Rust pourrait placer `b` avant `a` et obtenir une taille de 8
aussi, mais l'ordre des champs ne serait **pas garanti** : incompatible avec
une struct C correspondante.

`std::mem::size_of::<T>()` et `std::mem::align_of::<T>()` donnent ces valeurs à
la compilation. D'autres représentations existent (`repr(transparent)` pour un
wrapper à un seul champ non-ZST, `repr(u8)` pour les enums discrétisées).

## 5. `MaybeUninit<T>` (concept)

En Rust, toute valeur initialisée doit l'être : `let x: i32;` ne peut pas être
lu avant affectation. `std::mem::MaybeUninit<T>` permet d'allouer l'espace
sans initialiser la valeur (utile pour des API C qui remplissent un tampon, ou
pour éviter un double initialisation dans un tableau de grande taille).

```rust
let mut u = std::mem::MaybeUninit::<i32>::uninit();
unsafe {
    std::ptr::write(u.as_mut_ptr(), 42);
    let initialized = u.assume_init();
}
```

`assume_init()` est `unsafe` : l'appelant doit garantir que la mémoire a bien
été écrite avec une valeur valide de `T`. Une lecture d'une `MaybeUninit`
non initialisée est un comportement indéfini.

## 6. `macro_rules!` : macros déclaratives

Les macros opèrent sur la **syntaxe** avant la typage : elles permettent
d'écrire des motifs que les fonctions ne peuvent pas exprimer (nombre variable
d'arguments, immersion de identifiants, génération d'implémentations).

```rust
#[macro_export]
macro_rules! vec_sum {
    ($($x:expr),+ $(,)?) => {
        todo!()
    };
}
```

- `#[macro_export]` rend la macro disponible à la racine de la crate (`use
  chapitre_19_bas_niveau_et_macros::vec_sum;`).
- `$x:expr` capture une expression ; `$(...),+` répète une ou plusieurs fois,
  séparées par des virgules ; `$(,)?` autorise une virgule finale optionnelle.
- Dans le corps, `$($x)+` « déroule » les captures.
- Les macros sont **hygiéniques** : les variables locales créées par la macro ne
  capturent pas accidentellement celles de l'appelant.

D'autres fragments que `expr` existent : `ident`, `ty`, `item`, `stmt`, `pat`,
`literal`, `block`, `path`, `vis`, `meta`. Pour des transformations plus complexes,
il existe les macros procédurales (`#[derive]`, attributs, function-like) dans
une crate dédiée `proc-macro = true`.

> Comparaison : macros C (`#define`, substitution textuelle dangereuse),
> templates C++ (génération de code à la compilation), macros Python/Ruby
> (métaprogrammation à l'exécution). Les `macro_rules!` Rust sont vérifiées
> syntaxiquement et hygiéniques ; elles ne peuvent pas « faire ce qu'elles
> veulent » avec le texte brut.

## 7. Quand éviter `unsafe` ?

1. **Pour gagner quelques nanosecondes** : le compilateur optimise déjà très
   bien le code sûr ; mesurer avant (`criterion`, benchmarks) et documenter.
2. **Pour contourner le borrow checker** : c'est presque toujours un signe que
   la structure de données doit être repensée (`Rc<RefCell<T>>`, arène, indices).
3. **Sans documenter `# Safety`** : toute fonction `unsafe` doit énoncer les
   invariants que l'appelant doit respecter.
4. **Sans tests** : tout bloc `unsafe` mérite un test qui exerce les cas limites
   (pointeur nul, longueur 0, débordement, alignement) — et idéalement Miri
   pour détecter l'UB.

Regle d'or : **encapsuler** le `unsafe` dans une petite fonction sûre dont on
prouve les invariants, afin que le reste du code reste 100 % safe.

## 8. Pièges classiques

1. **Oublier `#[repr(C)]`** avant de partager une struct avec du C : layout non
   garanti.
2. **Confondre `ptr.add(len)` et `ptr.add(len - 1)`** : `add` compte en
   éléments, pas en octets ; `ptr.add(len)` est le pointeur *juste après* le
   dernier élément (valide pour la comparaison, invalide à déréférencer).
3. **Déréférencer un pointeur nul** : UB immédiat ; toujours tester
   `ptr.is_null()` avant.
4. **Utiliser `&mut` pour construire un pointeur puis le conserver** : les
   références portent des garanties d'aliasing ; utiliser `as_ptr()` /
   `as_mut_ptr()` et `MaybeUninit` si nécessaire.
5. **Appeler `assume_init()` trop tôt** : UB ; ne l'appeler qu'après une
   écriture effective.
6. **Paniquer à travers `extern "C"`** : abort du processus ; attraper les
   paniques à la frontière FFI (`std::panic::catch_unwind`) si l'appelant est C.

## 9. Exercices

Complétez `src/lib.rs` en remplaçant chaque `todo!()` par le code qui satisfait
le contrat. Std uniquement, **aucune dépendance externe** (pas de `libc`).

### Exercice 1 — `pair_layout`

```rust
pub fn pair_layout() -> (usize, usize)
```

Retourne `(std::mem::size_of::<Pair>(), std::mem::align_of::<Pair>())`.

### Exercice 2 — `ffi_add`

```rust
#[no_mangle]
pub extern "C" fn ffi_add(a: i32, b: i32) -> i32
```

Retourne `a + b`. Fonction `extern "C"` définie en Rust : aucun linker externe
n'est nécessaire.

### Exercice 3 — `sum_raw`

```rust
pub unsafe fn sum_raw(ptr: *const i32, len: usize) -> Option<i32>
```

`None` si `ptr.is_null()` ou `len == 0` ; sinon somme des `len` `i32` via
`*ptr.add(i)` dans un bloc `unsafe`. Conserver la section `# Safety` de la
doc-comment.

### Exercice 4 — `vec_sum!`

```rust
#[macro_export]
macro_rules! vec_sum {
    ($($x:expr),+ $(,)?) => {
        todo!()
    };
}
```

Remplacer `todo!()` par l'expression qui somme exactement les éléments capturés
(par exemple `vec_sum!(1, 2, 3) == 6`, `vec_sum!(10,) == 10`, `vec_sum!(7) == 7`).
**La formule de la solution n'est pas donnée ici** : à vous de trouver comment
dérouler `$($x)+`.

## 10. Vérification

Depuis `chapitre-19-bas-niveau-et-macros` :

```powershell
.\verify.ps1
```

`tests/exercises.rs` et `checks/hidden/extra.rs` servent de spécification
exécutable : ils compilent avec `todo!()` mais échouent à l'exécution tant que
les exercices ne sont pas terminés.
