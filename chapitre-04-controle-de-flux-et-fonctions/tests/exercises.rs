use chapitre_04_controle_de_flux_et_fonctions::{
    clamp, fibonacci, first_word, fizzbuzz, sum_even_below,
};

#[test]
fn fizzbuzz_multiples_and_plain_numbers() {
    assert_eq!(fizzbuzz(1), "1");
    assert_eq!(fizzbuzz(2), "2");
    assert_eq!(fizzbuzz(3), "fizz");
    assert_eq!(fizzbuzz(5), "buzz");
    assert_eq!(fizzbuzz(15), "fizzbuzz");
}

#[test]
fn fizzbuzz_zero_and_larger_multiples() {
    assert_eq!(fizzbuzz(0), "0");
    assert_eq!(fizzbuzz(30), "fizzbuzz");
    assert_eq!(fizzbuzz(45), "fizzbuzz");
    assert_eq!(fizzbuzz(98), "98");
    assert_eq!(fizzbuzz(100), "buzz");
}

#[test]
fn fizzbuzz_max_boundary() {
    assert_eq!(fizzbuzz(u32::MAX), u32::MAX.to_string());
    assert_eq!(fizzbuzz(u32::MAX - 1), "buzz");
}

#[test]
fn clamp_inside_and_at_bounds() {
    assert_eq!(clamp(5, 0, 10), 5);
    assert_eq!(clamp(0, 0, 10), 0);
    assert_eq!(clamp(10, 0, 10), 10);
}

#[test]
fn clamp_below_and_above_range() {
    assert_eq!(clamp(-100, -10, 10), -10);
    assert_eq!(clamp(100, -10, 10), 10);
    assert_eq!(clamp(0, 5, 5), 5);
}

#[test]
fn clamp_extremes_and_invalid_range_panics() {
    assert_eq!(clamp(i32::MIN, i32::MIN, i32::MAX), i32::MIN);
    assert_eq!(clamp(i32::MAX, i32::MIN, i32::MAX), i32::MAX);
    assert!(std::panic::catch_unwind(|| clamp(0, 10, 5)).is_err());
}

#[test]
fn fibonacci_base_and_first_terms() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(2), 1);
    assert_eq!(fibonacci(3), 2);
    assert_eq!(fibonacci(4), 3);
    assert_eq!(fibonacci(5), 5);
    assert_eq!(fibonacci(6), 8);
}

#[test]
fn fibonacci_middle_terms() {
    assert_eq!(fibonacci(10), 55);
    assert_eq!(fibonacci(20), 6765);
    assert_eq!(fibonacci(30), 832_040);
    assert_eq!(fibonacci(40), 102_334_155);
}

#[test]
fn fibonacci_saturation_at_u64_limit() {
    assert_eq!(fibonacci(93), 12_200_160_415_121_876_738);
    assert_eq!(fibonacci(94), u64::MAX);
    assert_eq!(fibonacci(95), u64::MAX);
    assert_eq!(fibonacci(200), u64::MAX);
    assert_eq!(fibonacci(u32::MAX), u64::MAX);
}

#[test]
fn sum_even_below_small_limits() {
    assert_eq!(sum_even_below(0), 0);
    assert_eq!(sum_even_below(1), 0);
    assert_eq!(sum_even_below(2), 0);
    assert_eq!(sum_even_below(3), 2);
    assert_eq!(sum_even_below(4), 2);
    assert_eq!(sum_even_below(5), 6);
    assert_eq!(sum_even_below(6), 6);
}

#[test]
fn sum_even_below_odd_and_even_limits() {
    assert_eq!(sum_even_below(10), 20);
    assert_eq!(sum_even_below(11), 20);
    assert_eq!(sum_even_below(100), 2450);
    assert_eq!(sum_even_below(101), 2450);
}

#[test]
fn sum_even_below_matches_formula() {
    for limit in [13_u32, 50, 256, 1000] {
        let k = (limit - 1) / 2;
        let expected = (k as u64) * ((k as u64) + 1);
        assert_eq!(sum_even_below(limit), expected);
    }
}

#[test]
fn first_word_without_whitespace_and_at_end() {
    assert_eq!(first_word("bonjour"), "bonjour");
    assert_eq!(first_word("bonjour "), "bonjour");
    assert_eq!(first_word("bonjour\n"), "bonjour");
    assert_eq!(first_word("bonjour\tmonde"), "bonjour");
}

#[test]
fn first_word_empty_and_leading_whitespace() {
    assert_eq!(first_word(""), "");
    assert_eq!(first_word(" "), "");
    assert_eq!(first_word("  abc"), "");
    assert_eq!(first_word("\n\t"), "");
}

#[test]
fn first_word_unicode_and_punctuation() {
    assert_eq!(first_word("héllo, monde!"), "héllo,");
    assert_eq!(first_word("🦀 rage"), "🦀");
    assert_eq!(first_word("a\u{00A0}b"), "a");
    assert_eq!(first_word("mot:fin;autre"), "mot:fin;autre");
}
