use chapitre_18_async_rust_et_tokio::{
    channel_pipeline, delayed_value, fetch_all, race_or_timeout,
};

#[tokio::test]
async fn delayed_value_returns_after_sleep() {
    assert_eq!(delayed_value(0, 42).await, 42);
    assert_eq!(delayed_value(5, 0).await, 0);
}

#[tokio::test]
async fn fetch_all_empty() {
    assert_eq!(fetch_all(vec![]).await, Vec::<u32>::new());
}

#[tokio::test]
async fn fetch_all_preserves_order() {
    assert_eq!(fetch_all(vec![3, 1, 4, 1, 5]).await, vec![3, 1, 4, 1, 5]);
}

#[tokio::test]
async fn race_or_timeout_success() {
    assert_eq!(race_or_timeout(200, 7).await, Some(7));
}

#[tokio::test]
async fn race_or_timeout_expired() {
    assert_eq!(race_or_timeout(5, 7).await, None);
}

#[tokio::test]
async fn channel_pipeline_empty() {
    assert_eq!(channel_pipeline(vec![]).await, Vec::<u32>::new());
}

#[tokio::test]
async fn channel_pipeline_doubles_in_order() {
    assert_eq!(
        channel_pipeline(vec![0, 1, 2, 10, 21]).await,
        vec![0, 2, 4, 20, 42]
    );
}
