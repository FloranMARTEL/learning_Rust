use chapitre_06_lifetimes::{common_prefix, excerpt, first_or_empty, longest, Excerpt};

#[test]
fn longest_owned_values_and_immutability() {
    let outer = String::from("alpha");
    let inner = String::from("bêta");
    let chose = longest(&outer, &inner);
    assert_eq!(chose, "alpha");
    assert_eq!(outer, "alpha");
    assert_eq!(inner, "bêta");
}

#[test]
fn longest_equal_char_counts_different_bytes() {
    assert_eq!(longest("éé", "ab"), "éé");
    assert_eq!(longest("ab", "éé"), "ab");
    assert_eq!(longest("🦀", "ab"), "ab");
}

#[test]
fn excerpt_content_all_boundaries_of_unicode() {
    let text = "é🦀!";
    for start in [0, 2, 6, 7] {
        let ex = excerpt(text, start);
        assert_eq!(ex.text, text);
        assert_eq!(ex.start, start);
        assert!(!ex.content().is_empty() || start == text.len());
    }
    assert_eq!(excerpt(text, 0).content(), "é🦀!");
    assert_eq!(excerpt(text, 2).content(), "🦀!");
    assert_eq!(excerpt(text, 6).content(), "!");
    assert_eq!(excerpt(text, 7).content(), "");
}

#[test]
fn excerpt_invalid_middle_of_multibyte_char_panics() {
    assert!(std::panic::catch_unwind(|| excerpt("é", 1)).is_err());
    assert!(std::panic::catch_unwind(|| excerpt("🦀", 1)).is_err());
    assert!(std::panic::catch_unwind(|| excerpt("🦀", 3)).is_err());
}

#[test]
fn first_or_empty_punctuation_and_lifetime() {
    assert_eq!(first_or_empty("..."), "...");
    assert_eq!(first_or_empty(" \t token, suite"), "token,");
    assert_eq!(first_or_empty("a".repeat(50).as_str()), "a".repeat(50));
}

#[test]
fn common_prefix_edge_cases_and_unicode() {
    assert_eq!(common_prefix("", ""), "");
    assert_eq!(common_prefix("a", "b"), "");
    assert_eq!(common_prefix("préfixe", "préparation"), "pré");
    assert_eq!(common_prefix("🦀🦀", "🦀a"), "🦀");
    assert_eq!(common_prefix("é", "éa"), "é");
}

#[test]
fn excerpt_struct_clone_and_equality() {
    let ex: Excerpt<'_> = excerpt("bonjour", 3);
    let clone = ex.clone();
    assert_eq!(ex, clone);
    assert_eq!(clone.content(), "jour");
}
