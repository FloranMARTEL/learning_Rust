use chapitre_23_sqlx_et_sqlite::{
    create_pool, delete_todo, find_todo, insert_todo, list_todos, run_migrations, TodoRow,
};
use sqlx::SqlitePool;

async fn setup() -> SqlitePool {
    let pool = create_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn empty_database() {
    let pool = setup().await;
    assert!(list_todos(&pool).await.unwrap().is_empty());
    assert_eq!(find_todo(&pool, 1).await.unwrap(), None);
    assert!(!delete_todo(&pool, 1).await.unwrap());
}

#[tokio::test]
async fn insert_and_find() {
    let pool = setup().await;
    let row = insert_todo(&pool, "Première tâche").await.unwrap();
    assert_eq!(row.id, 1);
    assert_eq!(row.title, "Première tâche");
    assert!(!row.done);

    assert_eq!(find_todo(&pool, row.id).await.unwrap(), Some(row));
    assert_eq!(find_todo(&pool, 999).await.unwrap(), None);
}

#[tokio::test]
async fn insert_multiple_and_list_in_order() {
    let pool = setup().await;
    let a = insert_todo(&pool, "A").await.unwrap();
    let b = insert_todo(&pool, "B").await.unwrap();
    let c = insert_todo(&pool, "C").await.unwrap();
    assert_eq!((a.id, b.id, c.id), (1, 2, 3));
    assert_eq!(
        list_todos(&pool).await.unwrap(),
        vec![
            TodoRow {
                id: 1,
                title: "A".into(),
                done: false
            },
            TodoRow {
                id: 2,
                title: "B".into(),
                done: false
            },
            TodoRow {
                id: 3,
                title: "C".into(),
                done: false
            },
        ]
    );
}

#[tokio::test]
async fn delete_existing_and_missing() {
    let pool = setup().await;
    let row = insert_todo(&pool, "À supprimer").await.unwrap();
    assert!(delete_todo(&pool, row.id).await.unwrap());
    assert!(!delete_todo(&pool, row.id).await.unwrap());
    assert_eq!(find_todo(&pool, row.id).await.unwrap(), None);
    assert!(list_todos(&pool).await.unwrap().is_empty());
}

#[tokio::test]
async fn migrations_are_idempotent() {
    let pool = setup().await;
    run_migrations(&pool).await.unwrap();
    let row = insert_todo(&pool, "Toujours ok").await.unwrap();
    assert_eq!(row.title, "Toujours ok");
}
