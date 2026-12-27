use chapitre_13_tests_formatage_clippy::{chunk_size, factorial, is_palindrome, normalize};

#[test]
fn normalize_preserves_punctuation_and_inner_single_spaces() {
    assert_eq!(normalize("  a, b!  c? "), "a, b! c?");
    assert_eq!(normalize("a   b"), "a b");
    assert_eq!(normalize("x\ty"), "x y");
}

#[test]
fn normalize_idempotent() {
    let s = normalize("  Hello \t WORLD \n ");
    assert_eq!(s, "hello world");
    assert_eq!(normalize(&s), s);
}

#[test]
fn chunk_size_large_values() {
    assert_eq!(chunk_size(usize::MAX, 1), Ok(usize::MAX));
    assert_eq!(chunk_size(usize::MAX, 2), Ok(usize::MAX / 2 + 1));
    assert_eq!(chunk_size(1_000_000, 999), Ok(1002));
}

#[test]
fn is_palindrome_digits_and_mixed() {
    assert!(is_palindrome("12321"));
    assert!(is_palindrome("1, 2-3-2 1!"));
    assert!(!is_palindrome("12345"));
    assert!(is_palindrome(".,?!:;"));
    assert!(is_palindrome("A"));
    assert!(!is_palindrome("Aa"));
}

#[test]
fn is_palindrome_case_fold_unicode() {
    assert!(is_palindrome("Été"));
    assert!(is_palindrome("Été, ô été !"));
    assert!(!is_palindrome("Étéa"));
}

#[test]
fn factorial_monotonic_up_to_20() {
    let mut prev = 1_u64;
    assert_eq!(factorial(0), Some(prev));
    for n in 1..=20_u32 {
        let cur = factorial(n).unwrap();
        assert!(cur > prev);
        prev = cur;
    }
    assert_eq!(factorial(20), Some(prev));
    assert_eq!(factorial(21), None);
    assert_eq!(factorial(22), None);
}
