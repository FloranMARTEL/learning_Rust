use chapitre_07_structs_enums_pattern_matching::{
    is_published, next_status, parse_status, status_label, summarize, unwrap_or_default, Article,
    Status,
};

fn article(status: Status, views: u64) -> Article {
    Article {
        title: String::from("Titre"),
        status,
        views,
    }
}

#[test]
fn next_status_full_cycle() {
    assert_eq!(next_status(Status::Draft), Status::Published);
    assert_eq!(next_status(Status::Published), Status::Archived);
    assert_eq!(next_status(Status::Archived), Status::Archived);
}

#[test]
fn next_status_idempotent_on_archived() {
    let s = Status::Archived;
    assert_eq!(next_status(s.clone()), s.clone());
    assert_eq!(next_status(next_status(s.clone())), s);
}

#[test]
fn is_published_for_each_status() {
    assert!(!is_published(&article(Status::Draft, 0)));
    assert!(is_published(&article(Status::Published, 100)));
    assert!(!is_published(&article(Status::Archived, 999)));
}

#[test]
fn is_published_does_not_mutate_or_consume() {
    let a = article(Status::Published, 42);
    assert!(is_published(&a));
    assert_eq!(a.title, "Titre");
    assert_eq!(a.views, 42);
    assert_eq!(a.status, Status::Published);
}

#[test]
fn parse_status_exact_lowercase() {
    assert_eq!(parse_status("draft"), Some(Status::Draft));
    assert_eq!(parse_status("published"), Some(Status::Published));
    assert_eq!(parse_status("archived"), Some(Status::Archived));
}

#[test]
fn parse_status_case_insensitive_ascii() {
    assert_eq!(parse_status("DRAFT"), Some(Status::Draft));
    assert_eq!(parse_status("PuBlIsHeD"), Some(Status::Published));
    assert_eq!(parse_status("Archived"), Some(Status::Archived));
}

#[test]
fn parse_status_invalid_inputs() {
    assert_eq!(parse_status(""), None);
    assert_eq!(parse_status(" "), None);
    assert_eq!(parse_status(" draft"), None);
    assert_eq!(parse_status("draft "), None);
    assert_eq!(parse_status("DRAFTÉ"), None);
    assert_eq!(parse_status("deleted"), None);
}

#[test]
fn summarize_each_status_and_zero_views() {
    assert_eq!(
        summarize(&article(Status::Draft, 0)),
        "Titre [Draft] 0 vues"
    );
    assert_eq!(
        summarize(&article(Status::Published, 12)),
        "Titre [Published] 12 vues"
    );
    assert_eq!(
        summarize(&article(Status::Archived, u64::MAX)),
        format!("Titre [Archived] {} vues", u64::MAX)
    );
}

#[test]
fn summarize_custom_title_and_borrow() {
    let a = Article {
        title: String::from("Apprendre Rust"),
        status: Status::Published,
        views: 1_024,
    };
    assert_eq!(summarize(&a), "Apprendre Rust [Published] 1024 vues");
    assert_eq!(a.title, "Apprendre Rust");
}

#[test]
fn unwrap_or_default_some_and_none() {
    assert_eq!(unwrap_or_default(Some(0)), 0);
    assert_eq!(unwrap_or_default(Some(42)), 42);
    assert_eq!(unwrap_or_default(Some(-7)), -7);
    assert_eq!(unwrap_or_default(None), 0);
}

#[test]
fn unwrap_or_default_extremes() {
    assert_eq!(unwrap_or_default(Some(i32::MIN)), i32::MIN);
    assert_eq!(unwrap_or_default(Some(i32::MAX)), i32::MAX);
    let o = Some(5);
    assert_eq!(unwrap_or_default(o), 5);
    assert_eq!(unwrap_or_default(o), 5);
}

#[test]
fn status_label_each_variant() {
    assert_eq!(status_label(&Status::Draft), "Brouillon");
    assert_eq!(status_label(&Status::Published), "Publié");
    assert_eq!(status_label(&Status::Archived), "Archivé");
}

#[test]
fn status_label_with_accents_and_reuse() {
    let s = Status::Published;
    assert_eq!(status_label(&s), "Publié");
    assert_eq!(status_label(&s), "Publié");
    assert_eq!(s, Status::Published);
}
