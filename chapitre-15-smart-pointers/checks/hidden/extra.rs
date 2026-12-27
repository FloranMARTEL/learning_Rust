use chapitre_15_smart_pointers::{boxed_reverse, cow_normalize, node_sum, Cache, Node};
use std::borrow::Cow;

#[test]
fn deep_tree_sum() {
    let mut root = Node {
        value: 0,
        children: vec![],
    };
    for i in 1..=20 {
        root = Node {
            value: i,
            children: vec![root],
        };
    }
    assert_eq!(node_sum(&root), (1..=20).sum::<i32>());
}

#[test]
fn reverse_unicode_edge_cases() {
    assert_eq!(*boxed_reverse(String::from("é")), "é");
    assert_eq!(*boxed_reverse(String::from("𝕽𝖚𝖘𝖙")), "𝖙𝖘𝖚𝕽");
    assert_eq!(
        *boxed_reverse(String::from("ab\ncd")),
        "dc\nba"
    );
}

#[test]
fn cache_many_clones_and_keys() {
    let original = Cache::new();
    let clones: Vec<Cache> = (0..4).map(|_| original.clone()).collect();
    for (i, c) in clones.iter().enumerate() {
        c.insert(&format!("key-{i}"), &format!("val-{i}"));
    }
    assert_eq!(original.len(), 4);
    assert_eq!(original.get("key-2"), Some(String::from("val-2")));
    clones[0].insert("key-0", "updated");
    assert_eq!(original.get("key-0"), Some(String::from("updated")));
}

#[test]
fn cow_normalize_borrowed_variants() {
    let s = String::from("Éléphant");
    assert!(matches!(cow_normalize(&s), Cow::Borrowed("Éléphant")));
    let s2 = String::from("A");
    assert!(matches!(cow_normalize(&s2), Cow::Borrowed("A")));
}

#[test]
fn cow_normalize_owned_variants() {
    let cases = [("\tbonjour\n", "Bonjour"), ("élan", "Élan"), ("a b", "A b")];
    for (input, expected) in cases {
        let out = cow_normalize(input);
        assert!(matches!(out, Cow::Owned(_)), "attendu Owned pour {input:?}");
        assert_eq!(out.as_ref(), expected);
    }
}
