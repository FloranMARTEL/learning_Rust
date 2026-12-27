use chapitre_17_concurrence_std_thread::{concurrent_counters, sum_parallel, worker_pool};

#[test]
fn sum_parallel_large_numbers() {
    let values: Vec<u64> = (0..64).map(|i| u64::MAX / 100 - i).collect();
    let expected: u64 = values.iter().sum();
    assert_eq!(sum_parallel(values), expected);
}

#[test]
fn concurrent_counters_many_threads() {
    assert_eq!(concurrent_counters(8, 2000), 16_000);
}

#[test]
fn worker_pool_single_worker_and_large_values() {
    let jobs = vec![0_u64, 100_000, 50_000, 2];
    assert_eq!(worker_pool(jobs.clone(), 1), vec![0, 10_000_000_000, 2_500_000_000, 4]);
    assert_eq!(worker_pool(jobs, 4), vec![0, 10_000_000_000, 2_500_000_000, 4]);
}
