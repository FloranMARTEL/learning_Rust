use std::collections::HashMap;

use chapitre_08_collections_et_iterateurs::{
    increments, sum_of_squares, top_words, unique_preserve_order, word_frequencies, Countdown,
};

#[test]
fn word_frequencies_matches_manual_count_of_tokens() {
    let text = "Un, deux; un! TROIS deux un.";
    let counts = word_frequencies(text);
    assert_eq!(counts.len(), 3);
    assert_eq!(counts.get("un"), Some(&3));
    assert_eq!(counts.get("deux"), Some(&2));
    assert_eq!(counts.get("trois"), Some(&1));
    let total: usize = counts.values().sum();
    assert_eq!(total, text.split_whitespace().count());
}

#[test]
fn top_words_is_stable_deterministic() {
    let text = "z y x w z y x w a";
    let first = top_words(text, 10);
    let second = top_words(text, 10);
    assert_eq!(first, second);
    let mots: Vec<&str> = first.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(mots, vec!["w", "x", "y", "z", "a"]);
    assert_eq!(first[0].1, 2);
    assert_eq!(first[4].1, 1);
}

#[test]
fn top_words_n_larger_than_distinct_count() {
    let result = top_words("beta alpha", usize::MAX);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].0, "alpha");
    assert_eq!(result[1].0, "beta");
}

#[test]
fn unique_preserve_order_with_repeated_blocks() {
    let v = vec![5, 5, 1, 2, 1, 5, 2, 3, 3];
    assert_eq!(unique_preserve_order(&v), vec![5, 1, 2, 3]);
    assert_eq!(unique_preserve_order(&[-1, -1, -1]), vec![-1]);
}

#[test]
fn sum_of_squares_identity_and_larger_values() {
    assert_eq!(sum_of_squares(&[10, 20, 30]), 1_400);
    assert_eq!(sum_of_squares(&[-100, 100]), 20_000);
    assert_eq!(sum_of_squares(&[1_000_000]), 1_000_000_000_000);
}

#[test]
fn countdown_sum_and_exhaustion() {
    let values: Vec<i32> = Countdown::new(10).collect();
    assert_eq!(values.len(), 11);
    assert_eq!(values.iter().sum::<i32>(), 55);
    let mut c = Countdown::new(0);
    assert_eq!(c.next(), Some(0));
    assert_eq!(c.next(), None);
}

#[test]
fn increments_large_prefix_and_iterator_sum() {
    let v = increments(100);
    assert_eq!(v.len(), 100);
    assert_eq!(v.iter().sum::<usize>(), 4_950);
    assert_eq!(v.first(), Some(&0));
    assert_eq!(v.last(), Some(&99));
    let map: HashMap<usize, usize> = increments(3).into_iter().map(|x| (x, x * x)).collect();
    assert_eq!(map.get(&2), Some(&4));
}
