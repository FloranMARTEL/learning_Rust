use chapitre_20_bilan_partie_3::{aggregate_batches, top_keys, SharedStore};
use std::collections::HashMap;

#[test]
fn shared_store_independent_snapshots() {
    let store = SharedStore::new();
    store.add("k", 1);
    let mut snap = store.snapshot();
    snap.insert("autre".to_string(), 99);
    assert_eq!(store.snapshot(), HashMap::from([("k".to_string(), 1)]));
}

#[test]
fn top_keys_unicode_and_zero_amounts() {
    let store = SharedStore::new();
    store.add("é", 0);
    store.add("a", 0);
    store.add("z", 0);
    assert_eq!(top_keys(&store, 2), vec!["a", "é"]);
    store.add("é", 100);
    assert_eq!(top_keys(&store, 1), vec!["é"]);
}

#[tokio::test]
async fn aggregate_batches_many_batches() {
    let batches: Vec<Vec<(String, u64)>> = (0..16)
        .map(|i| {
            vec![
                (format!("k{}", i % 4), 2),
                (format!("k{}", (i + 1) % 4), 3),
            ]
        })
        .collect();
    let out = aggregate_batches(batches).await;
    assert_eq!(out.len(), 4);
    assert_eq!(out.values().sum::<u64>(), 16 * 5);
    assert!(out.values().all(|&v| v == 20));
}

#[tokio::test]
async fn aggregate_batches_then_top_keys() {
    let store = SharedStore::new();
    let aggregated = aggregate_batches(vec![
        vec![("x".into(), 7)],
        vec![("y".into(), 9), ("x".into(), 1)],
    ])
    .await;
    for (k, v) in aggregated {
        store.add(&k, v);
    }
    assert_eq!(top_keys(&store, 2), vec!["y", "x"]);
}
