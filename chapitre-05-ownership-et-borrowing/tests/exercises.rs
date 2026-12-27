use chapitre_05_ownership_et_borrowing::{
    append_mut, borrow_len, clone_and_consume, filter_owned, longest_string, sort_in_place,
    take_and_return,
};

#[test]
fn take_and_return_nominal_and_empty() {
    assert_eq!(take_and_return(String::from("rust")), "rust!");
    assert_eq!(take_and_return(String::new()), "!");
    assert_eq!(take_and_return(String::from("héllo")), "héllo!");
}

#[test]
fn take_and_return_after_clone_keeps_original() {
    let original = String::from("possession");
    let copie = original.clone();
    let modifie = take_and_return(original);
    assert_eq!(copie, "possession");
    assert_eq!(modifie, "possession!");
}

#[test]
fn take_and_return_empty_after_move() {
    let s = String::from("a");
    let t = take_and_return(s);
    let u = take_and_return(t);
    assert_eq!(u, "a!!");
}

#[test]
fn borrow_len_ascii_unicode_and_empty() {
    assert_eq!(borrow_len(""), 0);
    assert_eq!(borrow_len("hello"), 5);
    assert_eq!(borrow_len("héllo"), 5);
    assert_eq!(borrow_len("🦀"), 1);
    assert_eq!(borrow_len("e\u{0301}"), 2);
}

#[test]
fn borrow_len_does_not_consume_owner() {
    let s = String::from("emprunt");
    let n = borrow_len(&s);
    let m = borrow_len(&s);
    assert_eq!(n, 7);
    assert_eq!(m, 7);
    assert_eq!(s, "emprunt");
}

#[test]
fn append_mut_adds_suffix_in_place() {
    let mut s = String::from("Rust");
    append_mut(&mut s, "!");
    assert_eq!(s, "Rust!");
    append_mut(&mut s, " est fun");
    assert_eq!(s, "Rust! est fun");
}

#[test]
fn append_mut_empty_parts_and_borrowed_suffix() {
    let mut target = String::new();
    let suffix = String::from("abc");
    append_mut(&mut target, &suffix);
    append_mut(&mut target, "");
    assert_eq!(target, "abc");
    assert_eq!(suffix, "abc");
}

#[test]
fn append_mut_unicode() {
    let mut target = String::from("café");
    append_mut(&mut target, " 🦀");
    assert_eq!(target, "café 🦀");
}

#[test]
fn longest_string_picks_longer_by_char_count() {
    assert_eq!(
        longest_string(String::from("court"), String::from("beaucoup plus long")),
        "beaucoup plus long"
    );
    assert_eq!(
        longest_string(String::from("beaucoup plus long"), String::from("court")),
        "beaucoup plus long"
    );
}

#[test]
fn longest_string_tie_returns_first_argument() {
    assert_eq!(
        longest_string(String::from("abc"), String::from("xyz")),
        "abc"
    );
    assert_eq!(longest_string(String::new(), String::new()), "");
}

#[test]
fn longest_string_counts_characters_not_bytes() {
    assert_eq!(
        longest_string(String::from("éééé"), String::from("abcd")),
        "éééé"
    );
    assert_eq!(
        longest_string(String::from("éééé"), String::from("abcde")),
        "abcde"
    );
    assert_eq!(
        longest_string(String::from("🦀🦀"), String::from("abcd")),
        "abcd"
    );
}

#[test]
fn filter_owned_keeps_threshold_and_order() {
    let v = vec![5, -1, 3, 0, 10, 3];
    assert_eq!(filter_owned(v, 3), vec![5, 3, 10, 3]);
}

#[test]
fn filter_owned_empty_and_extreme_thresholds() {
    assert_eq!(filter_owned(Vec::new(), 0), Vec::<i32>::new());
    assert_eq!(filter_owned(vec![1, 2, 3], i32::MIN), vec![1, 2, 3]);
    assert_eq!(filter_owned(vec![1, 2, 3], i32::MAX), Vec::<i32>::new());
    assert_eq!(
        filter_owned(vec![i32::MIN, 0, i32::MAX], 0),
        vec![0, i32::MAX]
    );
}

#[test]
fn sort_in_place_sorts_nominal_and_duplicates() {
    let mut v = [3, -1, 2, 3, 0];
    sort_in_place(&mut v);
    assert_eq!(v, [-1, 0, 2, 3, 3]);
}

#[test]
fn sort_in_place_empty_single_and_extremes() {
    let mut empty: [i32; 0] = [];
    sort_in_place(&mut empty);
    let mut single = [42];
    sort_in_place(&mut single);
    assert_eq!(single, [42]);
    let mut v = [i32::MAX, 0, i32::MIN, -7];
    sort_in_place(&mut v);
    assert_eq!(v, [i32::MIN, -7, 0, i32::MAX]);
}

#[test]
fn sort_in_place_accepts_vec_slice_coercion() {
    let mut v = vec![9, 4, 6];
    sort_in_place(&mut v[1..]);
    assert_eq!(v, vec![9, 4, 6]);
    sort_in_place(&mut v);
    assert_eq!(v, vec![4, 6, 9]);
}

#[test]
fn clone_and_consume_returns_independent_copy() {
    let source = "donnée";
    let (mut copie, len) = clone_and_consume(source);
    assert_eq!(len, 6);
    assert_eq!(copie, "donnée");
    copie.push('!');
    assert_eq!(copie, "donnée!");
    assert_eq!(source, "donnée");
}

#[test]
fn clone_and_consume_empty_and_unicode() {
    assert_eq!(clone_and_consume(""), (String::new(), 0));
    assert_eq!(clone_and_consume("🦀é"), (String::from("🦀é"), 2));
}

#[test]
fn move_clone_and_borrow_interaction() {
    let texte = String::from("abc");
    let copie = texte.clone();
    let longueur = borrow_len(&texte);
    let (clone2, len2) = clone_and_consume(&texte);
    assert_eq!(longueur, 3);
    assert_eq!(len2, 3);
    assert_eq!(clone2, "abc");
    let resultat = take_and_return(copie);
    assert_eq!(resultat, "abc!");
    assert_eq!(texte, "abc");
}
