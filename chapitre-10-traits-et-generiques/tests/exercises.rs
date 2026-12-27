use chapitre_10_traits_et_generiques::{
    concat_summaries, describe, largest, pair_sum, summarize_all, Article, Summary, Tweet,
};

fn article(title: &str, body: &str) -> Article {
    Article {
        title: String::from(title),
        body: String::from(body),
    }
}

fn tweet(username: &str, text: &str) -> Tweet {
    Tweet {
        username: String::from(username),
        text: String::from(text),
    }
}

#[test]
fn summary_for_article() {
    let a = article("Rust", "Ownership");
    assert_eq!(a.summary(), "Rust: Ownership");
    assert_eq!(a.title, "Rust");
    assert_eq!(a.body, "Ownership");
}

#[test]
fn summary_for_tweet() {
    let t = tweet("ada", "Hello");
    assert_eq!(t.summary(), "@ada: Hello");
    assert_eq!(t.username, "ada");
    assert_eq!(t.text, "Hello");
}

#[test]
fn summary_empty_fields() {
    assert_eq!(article("", "").summary(), ": ");
    assert_eq!(tweet("", "").summary(), "@: ");
}

#[test]
fn summarize_all_empty() {
    let items: [Article; 0] = [];
    assert!(summarize_all(&items).is_empty());
}

#[test]
fn summarize_all_articles_in_order() {
    let items = [
        article("A", "premier"),
        article("B", "deuxieme"),
        article("C", "troisieme"),
    ];
    assert_eq!(
        summarize_all(&items),
        vec!["A: premier", "B: deuxieme", "C: troisieme"]
    );
}

#[test]
fn summarize_all_tweets_in_order() {
    let items = [tweet("bob", "salut"), tweet("ada", "rust")];
    assert_eq!(summarize_all(&items), vec!["@bob: salut", "@ada: rust"]);
}

#[test]
fn largest_empty_and_single() {
    let empty: [i32; 0] = [];
    assert_eq!(largest(&empty), None);
    assert_eq!(largest(&[42]), Some(42));
}

#[test]
fn largest_integers() {
    assert_eq!(largest(&[-9, -2, -30]), Some(-2));
    assert_eq!(largest(&[3, 17, 5, 17, 1]), Some(17));
    assert_eq!(largest(&[i32::MIN, 0, i32::MAX]), Some(i32::MAX));
}

#[test]
fn largest_other_types() {
    assert_eq!(largest(&[1.5_f64, -2.0, 3.25]), Some(3.25));
    assert_eq!(largest(&[97_u8, 122, 109]), Some(122));
    assert_eq!(largest(&["a", "z", "m"]), Some("z"));
}

#[test]
fn pair_sum_integers_and_floats() {
    assert_eq!(pair_sum(2_i32, 3), 5);
    assert_eq!(pair_sum(-10_i64, 4), -6);
    assert_eq!(pair_sum(1.25_f64, 2.75), 4.0);
}

#[test]
fn describe_display_values() {
    assert_eq!(describe(&42), "42");
    assert_eq!(describe(&"bonjour"), "bonjour");
    assert_eq!(describe(&3.5_f64), "3.5");
    assert_eq!(describe(&true), "true");
}

#[test]
fn concat_summaries_empty_and_single() {
    assert_eq!(concat_summaries(&[]), "");
    let a = article("Titre", "Corps");
    assert_eq!(concat_summaries(&[&a]), "Titre: Corps");
}

#[test]
fn concat_summaries_mixed_types() {
    let a = article("A", "un");
    let t = tweet("ada", "deux");
    let b = article("B", "trois");
    assert_eq!(
        concat_summaries(&[&a, &t, &b]),
        "A: un | @ada: deux | B: trois"
    );
}

#[test]
fn concat_summaries_does_not_consume() {
    let a = article("A", "un");
    let t = tweet("ada", "deux");
    assert_eq!(concat_summaries(&[&a, &t]), "A: un | @ada: deux");
    assert_eq!(a.summary(), "A: un");
    assert_eq!(t.summary(), "@ada: deux");
}
