use chapitre_16_closures_et_iterateurs_avances::{
    apply_all, collect_results, fold_strings, make_adder, sum_pairs, unique_sorted,
};

#[test]
fn apply_all_closure_trait_object_compatible() {
    fn run(values: &[i32], f: &dyn Fn(i32) -> i32) -> Vec<i32> {
        apply_all(values, |x| f(x))
    }
    assert_eq!(run(&[2, 4], &|x| x / 2), vec![1, 2]);
}

#[test]
fn make_adder_composed() {
    let add3 = make_adder(3);
    let add4 = make_adder(4);
    assert_eq!(add3(add4(0)), 7);
    assert_eq!(add3(i32::MAX - 1), i32::MAX);
}

#[test]
fn fold_strings_from_vec_and_iterator() {
    let v = vec![String::from("x"), String::from("")];
    assert_eq!(fold_strings(v.clone()), "x, ");
    assert_eq!(fold_strings(v.into_iter().map(|s| s.to_uppercase())), "X, ");
}

#[test]
fn collect_results_whitespace_invalid() {
    assert_eq!(collect_results(&["+7", "0", "-0"]), Ok(vec![7, 0, 0]));
    assert!(collect_results(&[" 1"]).is_err());
    assert!(collect_results(&["1", "", "2"]).is_err());
}

#[test]
fn unique_sorted_from_iterator_chain() {
    let input = vec![5, 3, 5, 1, 3, 9, 1];
    assert_eq!(unique_sorted(input.iter().copied().filter(|x| x % 2 == 1)), vec![1, 3, 5, 9]);
}

#[test]
fn sum_pairs_large_inputs() {
    let a: Vec<i32> = (0..1000).collect();
    let b: Vec<i32> = (0..500).collect();
    let out = sum_pairs(&a, &b);
    assert_eq!(out.len(), 500);
    assert_eq!(out[0], 0);
    assert_eq!(out[499], 998);
}
