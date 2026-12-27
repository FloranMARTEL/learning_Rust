use chapitre_01_installation_et_outillage::{char_count, line_count, summary, word_count};

#[test]
fn line_count_only_crlf_and_trailing_separator() {
    assert_eq!(line_count("\r\n"), 1);
    assert_eq!(line_count("\r\n\r\n"), 2);
    assert_eq!(line_count("x\r\n\r\n"), 2);
}

#[test]
fn word_count_all_kinds_of_whitespace() {
    assert_eq!(word_count("a\u{00A0}b\u{3000}c"), 3);
    assert_eq!(word_count("a,\nb"), 2);
}

#[test]
fn char_count_mixed_multibyte_and_newlines() {
    assert_eq!(char_count("αβγ\nδ"), 5);
    assert_eq!(char_count("\r\n"), 2);
}

#[test]
fn summary_exact_punctuation_and_spacing() {
    assert_eq!(summary("é\n🦀\n"), "2 lignes, 2 mots, 4 caracteres");
    assert_eq!(summary("\n"), "1 lignes, 0 mots, 1 caracteres");
}
