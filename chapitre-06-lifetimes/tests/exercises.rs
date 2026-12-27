use chapitre_06_lifetimes::{common_prefix, excerpt, first_or_empty, longest, Excerpt};

#[test]
fn longest_ascii_and_tie() {
    assert_eq!(longest("court", "beaucoup plus long"), "beaucoup plus long");
    assert_eq!(longest("beaucoup plus long", "court"), "beaucoup plus long");
    assert_eq!(longest("abc", "xyz"), "abc");
    assert_eq!(longest("", ""), "");
}

#[test]
fn longest_characters_not_bytes_and_owned_strings() {
    assert_eq!(longest("éééé", "abcd"), "éééé");
    assert_eq!(longest("🦀🦀", "abcdef"), "abcdef");
    let a = String::from("premier");
    let b = String::from("deuxième");
    assert_eq!(longest(&a, &b), "deuxième");
    assert_eq!(a, "premier");
    assert_eq!(b, "deuxième");
}

#[test]
fn longest_empty_vs_nonempty() {
    assert_eq!(longest("", "a"), "a");
    assert_eq!(longest("a", ""), "a");
}

#[test]
fn excerpt_valid_byte_boundaries() {
    assert_eq!(
        excerpt("bonjour le monde", 0),
        Excerpt {
            text: "bonjour le monde",
            start: 0
        }
    );
    assert_eq!(
        excerpt("bonjour le monde", 9),
        Excerpt {
            text: "bonjour le monde",
            start: 9
        }
    );
    assert_eq!(
        excerpt("café 🦀", 6),
        Excerpt {
            text: "café 🦀",
            start: 6
        }
    );
    assert_eq!(
        excerpt("abc", 3),
        Excerpt {
            text: "abc",
            start: 3
        }
    );
}

#[test]
fn excerpt_invalid_utf8_boundary_panics() {
    assert!(std::panic::catch_unwind(|| excerpt("é", 1)).is_err());
    assert!(std::panic::catch_unwind(|| excerpt("🦀", 2)).is_err());
    assert!(std::panic::catch_unwind(|| excerpt("abc", 4)).is_err());
    assert!(std::panic::catch_unwind(|| excerpt("", 1)).is_err());
}

#[test]
fn excerpt_content_from_various_starts() {
    assert_eq!(excerpt("bonjour le monde", 0).content(), "bonjour le monde");
    assert_eq!(excerpt("bonjour le monde", 9).content(), "monde");
    assert_eq!(excerpt("bonjour le monde", 16).content(), "");
    assert_eq!(excerpt("café 🦀", 5).content(), " 🦀");
    assert_eq!(excerpt("café 🦀", 6).content(), "🦀");
}

#[test]
fn excerpt_content_outlives_excerpt_borrow() {
    let owned = String::from("texte possédé");
    let contenu = {
        let ex = excerpt(&owned, 6);
        ex.content()
    };
    assert_eq!(contenu, "possédé");
    assert_eq!(owned, "texte possédé");
}

#[test]
fn first_or_empty_nominal_and_whitespace() {
    assert_eq!(first_or_empty("un deux trois"), "un");
    assert_eq!(first_or_empty("  un deux"), "un");
    assert_eq!(first_or_empty("\n\tun"), "un");
    assert_eq!(first_or_empty("un\ndeux"), "un");
}

#[test]
fn first_or_empty_empty_and_only_whitespace() {
    assert_eq!(first_or_empty(""), "");
    assert_eq!(first_or_empty(" "), "");
    assert_eq!(first_or_empty(" \t\r\n\u{00A0}"), "");
}

#[test]
fn first_or_empty_unicode_and_static_literal() {
    assert_eq!(first_or_empty("héllo, monde"), "héllo,");
    assert_eq!(first_or_empty("🦀 rust"), "🦀");
    let vide: &'static str = first_or_empty("   ");
    assert_eq!(vide, "");
}

#[test]
fn common_prefix_ascii_and_full_prefix() {
    assert_eq!(common_prefix("abcdef", "abcxyz"), "abc");
    assert_eq!(common_prefix("abc", "abcdef"), "abc");
    assert_eq!(common_prefix("abcdef", "abcdef"), "abcdef");
    assert_eq!(common_prefix("", "abc"), "");
    assert_eq!(common_prefix("abc", ""), "");
}

#[test]
fn common_prefix_unicode_char_boundaries() {
    assert_eq!(common_prefix("café", "cafè"), "caf");
    assert_eq!(common_prefix("é", "è"), "");
    assert_eq!(common_prefix("éclair", "élan"), "é");
    assert_eq!(common_prefix("🦀a", "🦀b"), "🦀");
}

#[test]
fn common_prefix_owned_strings_and_no_shared_chars() {
    let a = String::from("hello world");
    let b = String::from("hello rust");
    assert_eq!(common_prefix(&a, &b), "hello ");
    assert_eq!(common_prefix("abc", "xyz"), "");
    assert_eq!(a, "hello world");
    assert_eq!(b, "hello rust");
}
