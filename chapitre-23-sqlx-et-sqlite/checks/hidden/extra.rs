use chapitre_23_sqlx_et_sqlite::{
    create_pool, delete_todo, find_todo, insert_todo, list_todos, run_migrations,
};

#[tokio::test]
async fn two_independent_memory_pools() {
    let p1 = create_pool("sqlite::memory:").await.unwrap();
    let p2 = create_pool("sqlite::memory:").await.unwrap();
    run_migrations(&p1).await.unwrap();
    run_migrations(&p2).await.unwrap();
    insert_todo(&p1, "dans p1").await.unwrap();
    assert_eq!(list_todos(&p1).await.unwrap().len(), 1);
    assert!(list_todos(&p2).await.unwrap().is_empty());
}

#[tokio::test]
async fn delete_middle_keeps_others() {
    let pool = create_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    let a = insert_todo(&pool, "a").await.unwrap();
    let b = insert_todo(&pool, "b").await.unwrap();
    let c = insert_todo(&pool, "c").await.unwrap();
    assert!(delete_todo(&pool, b.id).await.unwrap());
    let remaining = list_todos(&pool).await.unwrap();
    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0], a);
    assert_eq!(remaining[1], c);
}

#[tokio::test]
async fn find_negative_and_zero_ids() {
    let pool = create_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    assert_eq!(find_todo(&pool, 0).await.unwrap(), None);
    assert_eq!(find_todo(&pool, -1).await.unwrap(), None);
    assert!(!delete_todo(&pool, -1).await.unwrap());
}

#[tokio::test]
async fn unicode_titles_and_default_done() {
    let pool = create_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    let row = insert_todo(&pool, "Écrire l'API — 🚀").await.unwrap();
    let fetched = find_todo(&pool, row.id).await.unwrap().unwrap();
    assert_eq!(fetched.title, "Écrire l'API — 🚀");
    assert!(!fetched.done);
}
