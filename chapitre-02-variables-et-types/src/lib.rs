#![allow(unused_variables)]

/// Convertit une température en degrés Celsius vers les degrés Fahrenheit.
///
/// Contrat :
/// - Retourne `c * 9.0 / 5.0 + 32.0` (arithmétique en `f64`).
/// - Aucune validation ni arrondi : les valeurs spéciales `NaN`, `+inf` et
///   `-inf` se propagent selon les règles IEEE 754.
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Additionne deux entiers non signés `u8` sans débordement silencieux.
///
/// Contrat :
/// - Retourne `Some(a + b)` si la somme tient dans un `u8` (`<= 255`).
/// - Retourne `None` si la somme dépasse `u8::MAX`.
pub fn safe_add(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

/// Classe le signe d'un entier signé `i32`.
///
/// Contrat :
/// - Retourne `"negatif"` si `n < 0`.
/// - Retourne `"zero"` si `n == 0`.
/// - Retourne `"positif"` si `n > 0`.
pub fn classify_sign(n: i32) -> &'static str {
    if n < 0 {
        return "negatif";
    } else if n > 0 {
        return "positif";
    }

    "zero"
}

/// Échange les valeurs pointées par `a` et `b`.
///
/// Contrat :
/// - Après l'appel, la valeur initiale de `*a` est dans `*b` et inversement.
/// - Fonctionne aussi si les deux valeurs sont égales.
/// - Ne retourne rien ; la mutation est visible par l'appelant via `&mut`.
pub fn swap(a: &mut i32, b: &mut i32) {
    // let tmp = *a;
    // *a = *b;
    // *b = tmp;
    std::mem::swap(&mut *a, &mut *b);
}

/// Formate une couleur RGB en notation hexadécimale.
///
/// Contrat :
/// - Retourne `"#RRGGBB"` avec exactement deux chiffres hexadécimaux
///   majuscules par composante (zéro padding inclus).
/// - Exemples : `(0, 0, 0)` → `"#000000"`, `(255, 255, 255)` → `"#FFFFFF"`,
///   `(10, 11, 15)` → `"#0A0B0F"`.
pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    let hex = format!("#{:02X}{:02X}{:02X}", r, g, b);
    hex
}

/// Calcule une aire `w * h` sans débordement silencieux.
///
/// Contrat :
/// - Retourne `Some(w * h)` si le produit tient dans un `u32`.
/// - Retourne `None` si le produit dépasse `u32::MAX` (y compris pour
///   `w == 0` ou `h == 0`, qui donnent toujours `Some(0)`).
pub fn area_checked(w: u32, h: u32) -> Option<u32> {
    w.checked_mul(h)
}
