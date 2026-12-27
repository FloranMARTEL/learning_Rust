use chapitre_05_ownership_et_borrowing::{
    append_mut, borrow_len, clone_and_consume, filter_owned, longest_string, sort_in_place,
    take_and_return,
};

#[test]
fn take_and_return_multiple_owned_strings() {
    let a = String::from("un");
    let b = String::from("deux");
    let ra = take_and_return(a);
    let rb = take_and_return(b);
    assert_eq!(ra, "un!");
    assert_eq!(rb, "deux!");
}

#[test]
fn borrow_len_whitespace_and_long_unicode() {
    assert_eq!(borrow_len(" \t\n"), 3);
    assert_eq!(borrow_len("🦀🦀🦀"), 3);
    assert_eq!(borrow_len("a".repeat(1000).as_str()), 1000);
}

#[test]
fn append_mut_repeated_calls_and_reborrow() {
    let mut s = String::from("x");
    for _ in 0..3 {
        append_mut(&mut s, "y");
    }
    let n = borrow_len(&s);
    append_mut(&mut s, "z");
    assert_eq!(s, "xyyyz");
    assert_eq!(n, 4);
}

#[test]
fn longest_string_empty_vs_nonempty_and_unicode_tie() {
    assert_eq!(longest_string(String::new(), String::from("a")), "a");
    assert_eq!(longest_string(String::from("a"), String::new()), "a");
    assert_eq!(longest_string(String::from("éé"), String::from("bb")), "éé");
}

#[test]
fn filter_owned_all_below_and_all_above() {
    let v = vec![-10, -5, 0];
    assert_eq!(filter_owned(v, 1), Vec::<i32>::new());
    assert_eq!(filter_owned(vec![10, 20], 0), vec![10, 20]);
    assert_eq!(filter_owned(vec![0, -1, 1], 0), vec![0, 1]);
}

#[test]
fn sort_in_place_already_sorted_and_reverse() {
    let mut asc = [1, 2, 3, 4];
    sort_in_place(&mut asc);
    assert_eq!(asc, [1, 2, 3, 4]);
    let mut desc = [4, 3, 2, 1];
    sort_in_place(&mut desc);
    assert_eq!(desc, [1, 2, 3, 4]);
}

#[test]
fn clone_and_consume_matches_borrow_len() {
    for s in ["", "a", "hello world", "éàü", "🦀 e"] {
        let (copy, len) = clone_and_consume(s);
        assert_eq!(copy, s);
        assert_eq!(len, borrow_len(s));
    }
}
