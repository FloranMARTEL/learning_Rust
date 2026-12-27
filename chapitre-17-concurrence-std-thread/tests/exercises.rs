use chapitre_17_concurrence_std_thread::{concurrent_counters, sum_parallel, worker_pool};

#[test]
fn sum_parallel_empty_and_small() {
    assert_eq!(sum_parallel(vec![]), 0);
    assert_eq!(sum_parallel(vec![42]), 42);
    assert_eq!(sum_parallel(vec![1, 2, 3]), 6);
}

#[test]
fn sum_parallel_many_values() {
    let values: Vec<u64> = (1..=10_000).collect();
    assert_eq!(sum_parallel(values), 10_000 * 10_001 / 2);
}

#[test]
fn concurrent_counters_zero_cases() {
    assert_eq!(concurrent_counters(0, 100), 0);
    assert_eq!(concurrent_counters(4, 0), 0);
}

#[test]
fn concurrent_counters_no_lost_updates() {
    assert_eq!(concurrent_counters(1, 1000), 1000);
    assert_eq!(concurrent_counters(4, 5000), 20_000);
}

#[test]
fn worker_pool_empty_cases() {
    assert_eq!(worker_pool(vec![], 4), Vec::<u64>::new());
    assert_eq!(worker_pool(vec![1, 2, 3], 0), Vec::<u64>::new());
}

#[test]
fn worker_pool_preserves_input_order() {
    let jobs = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    assert_eq!(
        worker_pool(jobs, 3),
        vec![1, 4, 9, 16, 25, 36, 49, 64, 81, 100]
    );
}

#[test]
fn worker_pool_more_workers_than_jobs() {
    assert_eq!(worker_pool(vec![3, 0, 7], 16), vec![9, 0, 49]);
}
