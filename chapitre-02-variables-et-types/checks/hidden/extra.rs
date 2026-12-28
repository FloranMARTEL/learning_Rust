use chapitre_02_variables_et_types::{
    area_checked, celsius_to_fahrenheit, classify_sign, rgb_to_hex, safe_add, swap,
};

#[test]
fn celsius_to_fahrenheit_small_values_and_rounding() {
    assert!((celsius_to_fahrenheit(0.1) - 32.18).abs() < 1e-9);
    assert!((celsius_to_fahrenheit(-0.1) - 31.82).abs() < 1e-9);
}

#[test]
fn safe_add_all_boundary_pairs() {
    assert_eq!(safe_add(127, 128), Some(255));
    assert_eq!(safe_add(128, 127), Some(255));
    assert_eq!(safe_add(254, 1), Some(255));
    assert_eq!(safe_add(254, 2), None);
}

#[test]
fn classify_sign_large_magnitudes() {
    assert_eq!(classify_sign(-2_147_483_647), "negatif");
    assert_eq!(classify_sign(2_147_483_646), "positif");
}

#[test]
fn swap_sequence_of_calls() {
    let mut a = -1;
    let mut b = 2;
    let mut c = -3;
    swap(&mut a, &mut b);
    swap(&mut b, &mut c);
    assert_eq!((a, b, c), (2, -3, -1));
}

#[test]
fn rgb_to_hex_each_nibble_value() {
    assert_eq!(rgb_to_hex(0x12, 0x34, 0x56), "#123456");
    assert_eq!(rgb_to_hex(0xAB, 0xCD, 0xEF), "#ABCDEF");
    assert_eq!(rgb_to_hex(0x01, 0x02, 0x03), "#010203");
}

#[test]
fn area_checked_asymmetric_products() {
    assert_eq!(area_checked(2, u32::MAX / 2), Some(u32::MAX - 1));
    assert_eq!(area_checked(65535, 65537), Some(u32::MAX));
    assert_eq!(area_checked(3, u32::MAX / 2), None);
    assert_eq!(area_checked(65_536, 65_536), None);
}
