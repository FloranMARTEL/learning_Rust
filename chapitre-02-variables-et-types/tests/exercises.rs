use chapitre_02_variables_et_types::{
    area_checked, celsius_to_fahrenheit, classify_sign, rgb_to_hex, safe_add, swap,
};

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "attendu {expected}, obtenu {actual}"
    );
}

#[test]
fn celsius_to_fahrenheit_reference_points() {
    assert_close(celsius_to_fahrenheit(0.0), 32.0);
    assert_close(celsius_to_fahrenheit(100.0), 212.0);
    assert_close(celsius_to_fahrenheit(-40.0), -40.0);
}

#[test]
fn celsius_to_fahrenheit_negative_and_fractional() {
    assert_close(celsius_to_fahrenheit(-17.5), 0.5);
    assert_close(celsius_to_fahrenheit(37.0), 98.6);
    assert_close(celsius_to_fahrenheit(-273.15), -459.67);
}

#[test]
fn celsius_to_fahrenheit_special_float_values() {
    assert!(celsius_to_fahrenheit(f64::NAN).is_nan());
    assert!(
        celsius_to_fahrenheit(f64::INFINITY).is_infinite()
            && celsius_to_fahrenheit(f64::INFINITY) > 0.0
    );
    assert!(
        celsius_to_fahrenheit(f64::NEG_INFINITY).is_infinite()
            && celsius_to_fahrenheit(f64::NEG_INFINITY) < 0.0
    );
}

#[test]
fn safe_add_zero_and_max_boundary() {
    assert_eq!(safe_add(0, 0), Some(0));
    assert_eq!(safe_add(0, 255), Some(255));
    assert_eq!(safe_add(255, 0), Some(255));
    assert_eq!(safe_add(100, 155), Some(255));
}

#[test]
fn safe_add_overflow_returns_none() {
    assert_eq!(safe_add(1, 255), None);
    assert_eq!(safe_add(255, 255), None);
    assert_eq!(safe_add(128, 128), None);
}

#[test]
fn classify_sign_negative_zero_positive() {
    assert_eq!(classify_sign(-1), "negatif");
    assert_eq!(classify_sign(0), "zero");
    assert_eq!(classify_sign(1), "positif");
}

#[test]
fn classify_sign_i32_extremes() {
    assert_eq!(classify_sign(i32::MIN), "negatif");
    assert_eq!(classify_sign(i32::MAX), "positif");
}

#[test]
fn swap_distinct_values() {
    let mut a = 3;
    let mut b = 7;
    swap(&mut a, &mut b);
    assert_eq!((a, b), (7, 3));
}

#[test]
fn swap_negatives_and_equal_values() {
    let mut a = -5;
    let mut b = 0;
    swap(&mut a, &mut b);
    assert_eq!((a, b), (0, -5));

    let mut x = 42;
    let mut y = 42;
    swap(&mut x, &mut y);
    assert_eq!((x, y), (42, 42));
}

#[test]
fn swap_extreme_i32_values() {
    let mut a = i32::MIN;
    let mut b = i32::MAX;
    swap(&mut a, &mut b);
    assert_eq!((a, b), (i32::MAX, i32::MIN));
}

#[test]
fn rgb_to_hex_color_extremes() {
    assert_eq!(rgb_to_hex(0, 0, 0), "#000000");
    assert_eq!(rgb_to_hex(255, 255, 255), "#FFFFFF");
    assert_eq!(rgb_to_hex(255, 0, 0), "#FF0000");
    assert_eq!(rgb_to_hex(0, 255, 0), "#00FF00");
    assert_eq!(rgb_to_hex(0, 0, 255), "#0000FF");
}

#[test]
fn rgb_to_hex_zero_padding_and_uppercase() {
    assert_eq!(rgb_to_hex(10, 11, 15), "#0A0B0F");
    assert_eq!(rgb_to_hex(175, 255, 1), "#AFFF01");
    assert_eq!(rgb_to_hex(16, 2, 128), "#100280");
}

#[test]
fn area_checked_nominal_and_zero() {
    assert_eq!(area_checked(3, 4), Some(12));
    assert_eq!(area_checked(0, u32::MAX), Some(0));
    assert_eq!(area_checked(u32::MAX, 0), Some(0));
    assert_eq!(area_checked(1, u32::MAX), Some(u32::MAX));
}

#[test]
fn area_checked_max_boundary_and_overflow() {
    assert_eq!(area_checked(65535, 65537), Some(u32::MAX));
    assert_eq!(area_checked(65536, 65536), None);
    assert_eq!(area_checked(u32::MAX, 2), None);
    assert_eq!(area_checked(u32::MAX, u32::MAX), None);
}
