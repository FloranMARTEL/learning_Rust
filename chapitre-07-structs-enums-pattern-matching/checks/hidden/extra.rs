use chapitre_07_structs_enums_pattern_matching::{
    is_published, next_status, parse_status, status_label, summarize, unwrap_or_default, Article,
    Status,
};

#[test]
fn next_status_repeated_transitions() {
    let mut s = Status::Draft;
    assert_eq!(next_status(s.clone()), Status::Published);
    s = next_status(s);
    assert_eq!(s, Status::Published);
    assert_eq!(next_status(s.clone()), Status::Archived);
    s = next_status(s);
    for _ in 0..5 {
        assert_eq!(next_status(s.clone()), Status::Archived);
        s = next_status(s);
    }
    assert_eq!(s, Status::Archived);
}

#[test]
fn is_published_across_all_variants_and_views() {
    for status in [Status::Draft, Status::Published, Status::Archived] {
        let a = Article {
            title: String::new(),
            status: status.clone(),
            views: u64::MAX,
        };
        assert_eq!(is_published(&a), status == Status::Published);
    }
}

#[test]
fn parse_status_mixed_case_matrix() {
    let cases = [
        ("draft", Status::Draft),
        ("DRAFT", Status::Draft),
        ("DrAfT", Status::Draft),
        ("published", Status::Published),
        ("PUBLISHED", Status::Published),
        ("archived", Status::Archived),
        ("ARCHIVED", Status::Archived),
    ];
    for (input, expected) in cases {
        assert_eq!(parse_status(input), Some(expected), "input = {input}");
    }
}

#[test]
fn summarize_special_characters_in_title() {
    let a = Article {
        title: String::from("Café [spécial] 🏷"),
        status: Status::Draft,
        views: 0,
    };
    assert_eq!(summarize(&a), "Café [spécial] 🏷 [Draft] 0 vues");
}

#[test]
fn unwrap_or_default_and_status_label_consistency() {
    assert_eq!(unwrap_or_default(Some(i32::MAX)), i32::MAX);
    assert_eq!(unwrap_or_default(None), 0);
    for status in [Status::Draft, Status::Published, Status::Archived] {
        let label = status_label(&status);
        assert!(!label.is_empty());
    }
}

#[test]
fn article_clone_equality_and_parse_roundtrip() {
    let a = Article {
        title: String::from("Rust"),
        status: parse_status("PuBlIsHeD").unwrap(),
        views: 7,
    };
    let b = a.clone();
    assert_eq!(a, b);
    assert_eq!(status_label(&b.status), "Publié");
    assert!(is_published(&b));
}
