#![allow(unused_variables)]

/// Paire de champs de tailles différentes, avec layout compatible C.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    pub a: u8,
    pub b: u32,
}

/// Retourne `(size_of::<Pair>(), align_of::<Pair>())`.
pub fn pair_layout() -> (usize, usize) {
    todo!()
}

/// Additionne deux entiers via l'ABI C.
#[no_mangle]
pub extern "C" fn ffi_add(a: i32, b: i32) -> i32 {
    todo!()
}

/// Somme `len` entiers à partir d'un pointeur brut.
///
/// Contrat :
/// - `None` si `ptr.is_null()` ou `len == 0` ;
/// - sinon somme des `len` valeurs `*ptr.add(i)` pour `i` dans `0..len`.
///
/// # Safety
///
/// Si `ptr` n'est pas nul, il doit pointer vers au moins `len` valeurs `i32`
/// contiguës et valides (initialisées, alignées et non mutées concurremment)
/// pour toute la durée de l'appel.
pub unsafe fn sum_raw(ptr: *const i32, len: usize) -> Option<i32> {
    todo!()
}

/// Somme une liste non vide d'expressions.
///
/// Contrat : accepte une ou plusieurs expressions séparées par des virgules,
/// avec ou sans virgule finale, et retourne leur somme.
#[macro_export]
macro_rules! vec_sum {
    ($($x:expr),+ $(,)?) => {{
        let mut __sum: i32 = 0;
        $(let _ = $x;)+
        if true {
            todo!()
        } else {
            __sum
        }
    }};
}
