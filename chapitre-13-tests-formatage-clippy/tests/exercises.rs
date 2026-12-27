use chapitre_13_tests_formatage_clippy::{chunk_size, factorial, is_palindrome, normalize};

#[test]
fn normalize_basic() {
    assert_eq!(normalize("  Hello   World  "), "hello world");
    assert_eq!(normalize("Rust"), "rust");
    assert_eq!(normalize(""), "");
}

#[test]
fn normalize_all_whitespace_kinds() {
    assert_eq!(normalize("\t\n  a \r\n\t b   c \n"), "a b c");
    assert_eq!(normalize("   \t\n  "), "");
    assert_eq!(normalize("a\u{00a0}b"), "a b");
}

#[test]
fn normalize_unicode_case() {
    assert_eq!(normalize("  ÉTÉ   Été "), "été été");
    assert_eq!(normalize("ÜBER"), "über");
}

#[test]
fn chunk_size_zero_chunks_is_error() {
    assert_eq!(chunk_size(0, 0), Err(String::from("zero chunks")));
    assert_eq!(chunk_size(42, 0), Err(String::from("zero chunks")));
}

#[test]
fn chunk_size_exact_and_remainder() {
    assert_eq!(chunk_size(9, 3), Ok(3));
    assert_eq!(chunk_size(10, 3), Ok(4));
    assert_eq!(chunk_size(1, 3), Ok(1));
    assert_eq!(chunk_size(0, 3), Ok(0));
    assert_eq!(chunk_size(100, 7), Ok(15));
}

#[test]
fn chunk_size_more_chunks_than_items() {
    assert_eq!(chunk_size(2, 5), Ok(1));
    assert_eq!(chunk_size(1, 1), Ok(1));
    assert_eq!(chunk_size(0, 1), Ok(0));
}

#[test]
fn is_palindrome_simple_true_and_false() {
    assert!(is_palindrome(""));
    assert!(is_palindrome("a"));
    assert!(is_palindrome("aba"));
    assert!(is_palindrome("abba"));
    assert!(!is_palindrome("abc"));
    assert!(!is_palindrome("abca"));
}

#[test]
fn is_palindrome_ignores_case_and_punctuation() {
    assert!(is_palindrome("A man, a plan, a canal: Panama"));
    assert!(is_palindrome("No 'x' in Nixon"));
    assert!(is_palindrome("··!? ,."));
    assert!(!is_palindrome("Rust!"));
}

#[test]
fn is_palindrome_unicode() {
    assert!(is_palindrome("Été"));
    assert!(is_palindrome("Été, ô été !"));
}

#[test]
fn factorial_small_values() {
    assert_eq!(factorial(0), Some(1));
    assert_eq!(factorial(1), Some(1));
    assert_eq!(factorial(2), Some(2));
    assert_eq!(factorial(5), Some(120));
    assert_eq!(factorial(10), Some(3_628_800));
}

#[test]
fn factorial_limit_and_overflow() {
    assert_eq!(factorial(20), Some(2_432_902_008_176_640_000));
    assert_eq!(factorial(21), None);
    assert_eq!(factorial(100), None);
    assert_eq!(factorial(u32::MAX), None);
}
