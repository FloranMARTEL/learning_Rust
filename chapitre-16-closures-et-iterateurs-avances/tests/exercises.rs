use chapitre_16_closures_et_iterateurs_avances::{
    apply_all, collect_results, fold_strings, make_adder, sum_pairs, unique_sorted,
};

#[test]
fn apply_all_basic_and_empty() {
    assert_eq!(apply_all(&[], |x| x * 2), Vec::<i32>::new());
    assert_eq!(apply_all(&[1, 2, 3], |x| x * 2), vec![2, 4, 6]);
    assert_eq!(apply_all(&[-2, 0, 5], |x| x - 1), vec![-3, -1, 4]);
}

#[test]
fn apply_all_reads_environment() {
    let offset = 10;
    assert_eq!(apply_all(&[1, 2], |x| x + offset), vec![11, 12]);
}

#[test]
fn make_adder_several_instances() {
    let add5 = make_adder(5);
    let add_neg = make_adder(-3);
    assert_eq!(add5(0), 5);
    assert_eq!(add5(7), 12);
    assert_eq!(add_neg(10), 7);
}

#[test]
fn fold_strings_empty_single_many() {
    let empty: [String; 0] = [];
    assert_eq!(fold_strings(empty), "");
    assert_eq!(fold_strings([String::from("seul")]), "seul");
    assert_eq!(
        fold_strings([String::from("a"), String::from("b"), String::from("c")]),
        "a, b, c"
    );
}

#[test]
fn collect_results_ok_and_err() {
    assert_eq!(collect_results(&[]), Ok(vec![]));
    assert_eq!(collect_results(&["1", "-2", "300"]), Ok(vec![1, -2, 300]));
    assert!(collect_results(&["1", "oops", "3"]).is_err());
    assert!(collect_results(&["999999999999999999999999999"]).is_err());
}

#[test]
fn unique_sorted_various() {
    assert_eq!(unique_sorted([]), Vec::<i32>::new());
    assert_eq!(unique_sorted([3, 1, 2, 1, 3]), vec![1, 2, 3]);
    assert_eq!(unique_sorted([-5, 0, -5, 7, 0]), vec![-5, 0, 7]);
}

#[test]
fn sum_pairs_shortest_wins() {
    assert_eq!(sum_pairs(&[], &[1, 2]), vec![]);
    assert_eq!(sum_pairs(&[1, 2], &[]), vec![]);
    assert_eq!(sum_pairs(&[1, 2, 3], &[10, 20]), vec![11, 22]);
    assert_eq!(sum_pairs(&[1, 2], &[10, 20, 30]), vec![11, 22]);
    assert_eq!(sum_pairs(&[-1, 0, 1], &[1, 0, -1]), vec![0, 0, 0]);
}
