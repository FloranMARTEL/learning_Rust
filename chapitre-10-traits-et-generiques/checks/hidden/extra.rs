use chapitre_10_traits_et_generiques::{
    concat_summaries, describe, largest, pair_sum, summarize_all, Article, Summary, Tweet,
};

#[test]
fn derives_debug_and_clone() {
    let a = Article {
        title: String::from("Titre"),
        body: String::from("Corps"),
    };
    let copy = a.clone();
    assert_eq!(format!("{a:?}"), format!("{copy:?}"));
    assert_eq!(copy.summary(), "Titre: Corps");

    let t = Tweet {
        username: String::from("ada"),
        text: String::from("salut"),
    };
    let copy = t.clone();
    assert_eq!(format!("{t:?}"), format!("{copy:?}"));
    assert_eq!(copy.summary(), "@ada: salut");
}

#[test]
fn summary_unicode_and_punctuation() {
    let a = Article {
        title: String::from("Été"),
        body: String::from("café 🚀: oui"),
    };
    assert_eq!(a.summary(), "Été: café 🚀: oui");

    let t = Tweet {
        username: String::from("élise"),
        text: String::from("a: b | c"),
    };
    assert_eq!(t.summary(), "@élise: a: b | c");
}

#[test]
fn summarize_all_single_and_cloned_source() {
    let items = [Article {
        title: String::from("Un"),
        body: String::from("seul"),
    }];
    assert_eq!(summarize_all(&items), vec!["Un: seul"]);
    assert_eq!(summarize_all(&items), vec!["Un: seul"]);
}

#[test]
fn largest_unsigned_and_repeated_extremes() {
    assert_eq!(largest(&[0_u8]), Some(0));
    assert_eq!(largest(&[0_u8, 255, 255, 1]), Some(255));
    assert_eq!(largest(&[u64::MAX, 0, u64::MAX]), Some(u64::MAX));
    assert_eq!(largest(&[-1_i8, -128, -1]), Some(-1));
}

#[test]
fn largest_at_extremes_of_slice() {
    assert_eq!(largest(&[9, 1, 2, 3]), Some(9));
    assert_eq!(largest(&[1, 2, 3, 9]), Some(9));
}

#[test]
fn pair_sum_unsigned_and_zero() {
    assert_eq!(pair_sum(0_u32, 0), 0);
    assert_eq!(pair_sum(u32::MAX - 1, 1), u32::MAX);
    assert_eq!(pair_sum(0_usize, 7), 7);
}

#[test]
fn describe_does_not_add_quotes_or_debug_escapes() {
    assert_eq!(describe(&"a\nb"), "a\nb");
    assert_eq!(describe(&format!("{}-{}", 7, "x")), "7-x");
    assert_eq!(describe(&String::from("possédé")), "possédé");
}

#[test]
fn concat_summaries_repeated_and_trait_object_vec() {
    let a = Article {
        title: String::from("Un"),
        body: String::from("deux"),
    };
    let t = Tweet {
        username: String::from("bob"),
        text: String::from("trois"),
    };
    let refs: Vec<&dyn Summary> = vec![&a, &a, &t];
    assert_eq!(concat_summaries(&refs), "Un: deux | Un: deux | @bob: trois");
    assert_eq!(concat_summaries(&refs[0..0]), "");
}
