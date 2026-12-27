use chapitre_15_smart_pointers::{boxed_reverse, cow_normalize, node_sum, Cache, Node};
use std::borrow::Cow;

fn leaf(v: i32) -> Node {
    Node {
        value: v,
        children: vec![],
    }
}

#[test]
fn node_sum_leaf_and_tree() {
    assert_eq!(node_sum(&leaf(5)), 5);
    let tree = Node {
        value: 1,
        children: vec![
            Node {
                value: 2,
                children: vec![leaf(3), leaf(4)],
            },
            leaf(5),
        ],
    };
    assert_eq!(node_sum(&tree), 15);
}

#[test]
fn node_sum_negative_and_zero() {
    let tree = Node {
        value: -10,
        children: vec![leaf(3), leaf(7), leaf(0)],
    };
    assert_eq!(node_sum(&tree), 0);
}

#[test]
fn boxed_reverse_basic() {
    assert_eq!(*boxed_reverse(String::from("rust")), "tsur");
    assert_eq!(*boxed_reverse(String::new()), "");
}

#[test]
fn boxed_reverse_unicode() {
    assert_eq!(
        *boxed_reverse(String::from("été")),
        "été".chars().rev().collect::<String>()
    );
    assert_eq!(*boxed_reverse(String::from("a🙂b")), "b🙂a");
}

#[test]
fn cache_insert_get_and_replace() {
    let cache = Cache::new();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.get("missing"), None);

    cache.insert("lang", "rust");
    assert_eq!(cache.get("lang"), Some(String::from("rust")));
    assert_eq!(cache.len(), 1);
    assert!(!cache.is_empty());

    cache.insert("lang", "go");
    assert_eq!(cache.get("lang"), Some(String::from("go")));
    assert_eq!(cache.len(), 1);
}

#[test]
fn cache_is_shared_between_clones() {
    let a = Cache::new();
    let b = a.clone();
    a.insert("k", "v");
    assert_eq!(b.get("k"), Some(String::from("v")));
    b.insert("k2", "v2");
    assert_eq!(a.len(), 2);
}

#[test]
fn cow_normalize_borrowed_when_already_clean() {
    let out = cow_normalize("Bonjour");
    assert!(matches!(out, Cow::Borrowed("Bonjour")));
}

#[test]
fn cow_normalize_trims_and_capitalizes() {
    assert_eq!(cow_normalize("  hello  ").as_ref(), "Hello");
    assert_eq!(cow_normalize("rust").as_ref(), "Rust");
    assert_eq!(cow_normalize(" déjà").as_ref(), "Déjà");
}

#[test]
fn cow_normalize_empty_and_spaces() {
    assert_eq!(cow_normalize("").as_ref(), "");
    assert_eq!(cow_normalize("   ").as_ref(), "");
}
