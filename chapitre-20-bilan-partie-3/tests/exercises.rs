use chapitre_20_bilan_partie_3::{aggregate_batches, top_keys, SharedStore};
use std::collections::HashMap;

#[test]
fn shared_store_new_add_snapshot() {
    let store = SharedStore::new();
    assert!(store.snapshot().is_empty());

    store.add("a", 5);
    store.add("a", 3);
    store.add("b", 10);

    let expected = HashMap::from([("a".to_string(), 8), ("b".to_string(), 10)]);
    assert_eq!(store.snapshot(), expected);
}

#[test]
fn shared_store_clones_share_state() {
    let a = SharedStore::new();
    let b = a.clone();
    a.add("x", 4);
    b.add("x", 6);
    assert_eq!(a.snapshot().get("x"), Some(&10));
}

#[test]
fn top_keys_empty_and_zero() {
    let store = SharedStore::new();
    assert_eq!(top_keys(&store, 0), Vec::<String>::new());
    store.add("a", 1);
    assert_eq!(top_keys(&store, 0), Vec::<String>::new());
}

#[test]
fn top_keys_orders_by_value_then_name() {
    let store = SharedStore::new();
    store.add("beta", 10);
    store.add("alpha", 10);
    store.add("gamma", 20);
    store.add("delta", 5);
    assert_eq!(top_keys(&store, 3), vec!["gamma", "alpha", "beta"]);
    assert_eq!(
        top_keys(&store, 99),
        vec!["gamma", "alpha", "beta", "delta"]
    );
}

#[tokio::test]
async fn aggregate_batches_empty() {
    assert_eq!(aggregate_batches(vec![]).await, HashMap::new());
    assert_eq!(
        aggregate_batches(vec![vec![], vec![]]).await,
        HashMap::new()
    );
}

#[tokio::test]
async fn aggregate_batches_combines_all_keys() {
    let batches = vec![
        vec![("a".into(), 1), ("b".into(), 2)],
        vec![("a".into(), 10), ("c".into(), 3)],
        vec![("b".into(), 5), ("c".into(), 7)],
    ];
    let expected = HashMap::from([
        ("a".to_string(), 11),
        ("b".to_string(), 7),
        ("c".to_string(), 10),
    ]);
    assert_eq!(aggregate_batches(batches).await, expected);
}
