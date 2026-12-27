use chapitre_01_installation_et_outillage::{char_count, line_count, summary, word_count};

#[test]
fn line_count_empty() {
    assert_eq!(line_count(""), 0);
}

#[test]
fn line_count_single_line_without_final_newline() {
    assert_eq!(line_count("bonjour"), 1);
}

#[test]
fn line_count_final_newline_does_not_add_a_line() {
    assert_eq!(line_count("a\n"), 1);
    assert_eq!(line_count("a\nb\n"), 2);
}

#[test]
fn line_count_crlf_and_blank_lines() {
    assert_eq!(line_count("a\r\nb"), 2);
    assert_eq!(line_count("a\n\nb"), 3);
    assert_eq!(line_count("\n"), 1);
}

#[test]
fn word_count_empty_and_whitespace_only() {
    assert_eq!(word_count(""), 0);
    assert_eq!(word_count("   \t\n\r  "), 0);
}

#[test]
fn word_count_tabs_and_repeated_separators() {
    assert_eq!(word_count("un\tdeux   trois"), 3);
    assert_eq!(word_count("  alpha \n\t beta  "), 2);
}

#[test]
fn word_count_single_and_unicode_words() {
    assert_eq!(word_count("solitaire"), 1);
    assert_eq!(word_count("café 🦀 naïve"), 3);
}

#[test]
fn char_count_empty_and_ascii() {
    assert_eq!(char_count(""), 0);
    assert_eq!(char_count("rust"), 4);
}

#[test]
fn char_count_accents_and_emoji_count_characters_not_bytes() {
    assert_eq!(char_count("é"), 1);
    assert_eq!(char_count("🦀"), 1);
    assert_eq!(char_count("café 🦀"), 7);
}

#[test]
fn char_count_decomposed_accent() {
    assert_eq!(char_count("e\u{301}"), 2);
}

#[test]
fn summary_empty_string() {
    assert_eq!(summary(""), "0 lignes, 0 mots, 0 caracteres");
}

#[test]
fn summary_single_line_no_trailing_newline() {
    assert_eq!(summary("hello world"), "1 lignes, 2 mots, 11 caracteres");
}

#[test]
fn summary_multiline_with_crlf_and_tabs() {
    assert_eq!(summary("ab\tcd\r\n🦀"), "2 lignes, 3 mots, 8 caracteres");
}

#[test]
fn summary_whitespace_only() {
    assert_eq!(summary(" \n\t "), "2 lignes, 0 mots, 4 caracteres");
}
