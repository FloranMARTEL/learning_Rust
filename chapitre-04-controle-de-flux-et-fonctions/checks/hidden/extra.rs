use chapitre_04_controle_de_flux_et_fonctions::{
    clamp, fibonacci, first_word, fizzbuzz, sum_even_below,
};

#[test]
fn fizzbuzz_fixed_sequence_1_to_20() {
    let expected = [
        "1", "2", "fizz", "4", "buzz", "fizz", "7", "8", "fizz", "buzz", "11", "fizz", "13", "14",
        "fizzbuzz", "16", "17", "fizz", "19", "buzz",
    ];
    for (i, word) in expected.iter().enumerate() {
        assert_eq!(fizzbuzz(i as u32 + 1), *word, "n = {}", i + 1);
    }
}

#[test]
fn clamp_single_point_and_negative_ranges() {
    assert_eq!(clamp(7, 7, 7), 7);
    assert_eq!(clamp(-5, -10, -1), -5);
    assert_eq!(clamp(-20, -10, -1), -10);
    assert_eq!(clamp(0, -10, -1), -1);
    assert!(std::panic::catch_unwind(|| clamp(0, 1, 0)).is_err());
}

#[test]
fn fibonacci_monotonic_until_saturation() {
    let mut prev = fibonacci(0);
    let mut cur = fibonacci(1);
    assert_eq!((prev, cur), (0, 1));
    for n in 2..=95 {
        let next = fibonacci(n);
        assert_eq!(next, prev.saturating_add(cur), "n = {n}");
        assert!(next >= cur);
        prev = cur;
        cur = next;
    }
    assert_eq!(cur, u64::MAX);
}

#[test]
fn sum_even_below_consecutive_limits() {
    let mut running = 0_u64;
    for limit in 0..=40_u32 {
        assert_eq!(sum_even_below(limit), running, "limit = {limit}");
        if limit.is_multiple_of(2) {
            running += limit as u64;
        }
    }
}

#[test]
fn first_word_multiple_separators_and_unicode() {
    assert_eq!(first_word("un\ndeux trois"), "un");
    assert_eq!(first_word("\r\nrest"), "");
    assert_eq!(first_word("éàü\" suite"), "éàü\"");
    let long = "a".repeat(100);
    assert_eq!(first_word(&long), long);
}
