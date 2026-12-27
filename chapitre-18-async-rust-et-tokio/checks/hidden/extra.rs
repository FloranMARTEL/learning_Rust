use chapitre_18_async_rust_et_tokio::{channel_pipeline, delayed_value, fetch_all, race_or_timeout};

#[tokio::test]
async fn delayed_value_unicode_independent_values() {
    assert_eq!(delayed_value(1, u32::MAX).await, u32::MAX);
    assert_eq!(delayed_value(1, 99).await, 99);
}

#[tokio::test]
async fn fetch_all_many_values() {
    let values: Vec<u32> = (0..64).collect();
    assert_eq!(fetch_all(values.clone()).await, values);
}

#[tokio::test]
async fn race_or_timeout_boundary_like_cases() {
    assert_eq!(race_or_timeout(500, 123).await, Some(123));
    assert_eq!(race_or_timeout(1, 123).await, None);
}

#[tokio::test]
async fn channel_pipeline_large_sequence() {
    let inputs: Vec<u32> = (0..100).collect();
    let expected: Vec<u32> = inputs.iter().map(|v| v * 2).collect();
    assert_eq!(channel_pipeline(inputs).await, expected);
}
