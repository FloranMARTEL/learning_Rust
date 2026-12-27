use std::collections::HashMap;

use chapitre_08_collections_et_iterateurs::{
    increments, sum_of_squares, top_words, unique_preserve_order, word_frequencies, Countdown,
};

fn freqs(pairs: &[(&str, usize)]) -> HashMap<String, usize> {
    pairs
        .iter()
        .map(|(mot, n)| ((*mot).to_string(), *n))
        .collect()
}

#[test]
fn word_frequencies_simple_repetition() {
    assert_eq!(word_frequencies(""), HashMap::new());
    assert_eq!(word_frequencies("   \t\n "), HashMap::new());
    assert_eq!(word_frequencies("rust"), freqs(&[("rust", 1)]));
    assert_eq!(word_frequencies("rust rust"), freqs(&[("rust", 2)]));
}

#[test]
fn word_frequencies_case_and_punctuation() {
    assert_eq!(
        word_frequencies("Hello, hello! WORLD."),
        freqs(&[("hello", 2), ("world", 1)])
    );
    assert_eq!(
        word_frequencies("«Rust!» (Rust): ...RUST..."),
        freqs(&[("rust", 3)])
    );
}

#[test]
fn word_frequencies_empty_after_normalization() {
    assert_eq!(word_frequencies("!!! --- ..."), HashMap::new());
    assert_eq!(
        word_frequencies("... a ... b!"),
        freqs(&[("a", 1), ("b", 1)])
    );
    assert_eq!(
        word_frequencies("c'est l'été"),
        freqs(&[("c'est", 1), ("l'été", 1)])
    );
}

#[test]
fn word_frequencies_unicode_and_accents() {
    assert_eq!(word_frequencies("ÉTÉ été Été"), freqs(&[("été", 3)]));
    assert_eq!(word_frequencies("🦀, 🦀!"), freqs(&[("🦀", 2)]));
}

#[test]
fn top_words_frequency_descending() {
    assert_eq!(
        top_words("a b b c c c", 3),
        vec![
            ("c".to_string(), 3),
            ("b".to_string(), 2),
            ("a".to_string(), 1)
        ]
    );
}

#[test]
fn top_words_tie_break_alphabetically() {
    assert_eq!(
        top_words("bb aa bb aa cc", 3),
        vec![
            ("aa".to_string(), 2),
            ("bb".to_string(), 2),
            ("cc".to_string(), 1)
        ]
    );
}

#[test]
fn top_words_n_limits_and_empty() {
    assert_eq!(top_words("", 5), Vec::<(String, usize)>::new());
    assert_eq!(top_words("a b c", 0), Vec::<(String, usize)>::new());
    assert_eq!(top_words("a b c", 1), vec![("a".to_string(), 1)]);
    assert_eq!(
        top_words("a b", 10),
        vec![("a".to_string(), 1), ("b".to_string(), 1)]
    );
}

#[test]
fn top_words_normalizes_like_word_frequencies() {
    assert_eq!(
        top_words("Rust, RUST! Go.", 2),
        vec![("rust".to_string(), 2), ("go".to_string(), 1)]
    );
}

#[test]
fn unique_preserve_order_nominal() {
    assert_eq!(unique_preserve_order(&[]), Vec::<i32>::new());
    assert_eq!(unique_preserve_order(&[1]), vec![1]);
    assert_eq!(unique_preserve_order(&[3, 1, 3, 2, 1, 4]), vec![3, 1, 2, 4]);
}

#[test]
fn unique_preserve_order_all_equal_and_sorted() {
    assert_eq!(unique_preserve_order(&[7, 7, 7]), vec![7]);
    assert_eq!(unique_preserve_order(&[-2, -1, 0, 1]), vec![-2, -1, 0, 1]);
    assert_eq!(unique_preserve_order(&[0, -1, 0, -1]), vec![0, -1]);
}

#[test]
fn unique_preserve_order_extremes_and_no_mutation() {
    let v = vec![i32::MIN, i32::MAX, i32::MIN, 0, i32::MAX];
    assert_eq!(unique_preserve_order(&v), vec![i32::MIN, i32::MAX, 0]);
    assert_eq!(v, vec![i32::MIN, i32::MAX, i32::MIN, 0, i32::MAX]);
}

#[test]
fn sum_of_squares_empty_and_small() {
    assert_eq!(sum_of_squares(&[]), 0);
    assert_eq!(sum_of_squares(&[0]), 0);
    assert_eq!(sum_of_squares(&[3]), 9);
    assert_eq!(sum_of_squares(&[1, 2, 3, 4]), 30);
}

#[test]
fn sum_of_squares_negatives_and_symmetry() {
    assert_eq!(sum_of_squares(&[-1, -2, -3]), 14);
    assert_eq!(sum_of_squares(&[-5, 5]), 50);
    assert_eq!(sum_of_squares(&[0, -7, 0]), 49);
}

#[test]
fn countdown_collects_down_to_zero() {
    assert_eq!(Countdown::new(4).collect::<Vec<i32>>(), vec![4, 3, 2, 1, 0]);
    assert_eq!(Countdown::new(1).collect::<Vec<i32>>(), vec![1, 0]);
    assert_eq!(Countdown::new(0).collect::<Vec<i32>>(), vec![0]);
}

#[test]
fn countdown_negative_is_immediately_empty() {
    assert_eq!(Countdown::new(-1).collect::<Vec<i32>>(), Vec::<i32>::new());
    assert_eq!(
        Countdown::new(i32::MIN).collect::<Vec<i32>>(),
        Vec::<i32>::new()
    );
}

#[test]
fn countdown_public_field_and_manual_next() {
    let mut c = Countdown::new(2);
    assert_eq!(c.current, 2);
    assert_eq!(c.next(), Some(2));
    assert_eq!(c.current, 1);
    assert_eq!(c.next(), Some(1));
    assert_eq!(c.next(), Some(0));
    assert_eq!(c.current, -1);
    assert_eq!(c.next(), None);
    assert_eq!(c.next(), None);
}

#[test]
fn increments_lengths_and_values() {
    assert_eq!(increments(0), Vec::<usize>::new());
    assert_eq!(increments(1), vec![0]);
    assert_eq!(increments(5), vec![0, 1, 2, 3, 4]);
    assert_eq!(increments(10).len(), 10);
    assert_eq!(increments(10).last(), Some(&9));
}
