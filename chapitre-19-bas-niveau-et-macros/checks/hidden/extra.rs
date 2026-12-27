use chapitre_19_bas_niveau_et_macros::{ffi_add, pair_layout, sum_raw, vec_sum, Pair};
use std::mem::{align_of, size_of};

#[test]
fn pair_copy_and_debug() {
    let p = Pair { a: 7, b: 1000 };
    let q = p;
    assert_eq!(q.a, 7);
    assert_eq!(q.b, 1000);
    assert!(format!("{p:?}").contains("Pair"));
    assert_eq!(pair_layout(), (size_of::<Pair>(), align_of::<Pair>()));
}

#[test]
fn ffi_add_extremes() {
    assert_eq!(ffi_add(i32::MAX, -1), i32::MAX - 1);
    assert_eq!(ffi_add(i32::MIN, 0), i32::MIN);
}

#[test]
fn sum_raw_negative_and_single() {
    let arr = [-5_i32, 0, 7];
    unsafe {
        assert_eq!(sum_raw(arr.as_ptr(), 1), Some(-5));
        assert_eq!(sum_raw(arr.as_ptr(), 3), Some(2));
        assert_eq!(sum_raw(arr.as_ptr().add(1), 2), Some(7));
    }
}

#[test]
fn vec_sum_expressions_and_trailing_comma() {
    let x = 4;
    assert_eq!(vec_sum!(x * 2, 1 + 1,), 12);
    assert_eq!(vec_sum!(-1, -2, -3), -6);
}
