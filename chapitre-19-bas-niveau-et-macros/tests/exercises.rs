use chapitre_19_bas_niveau_et_macros::{ffi_add, pair_layout, sum_raw, vec_sum, Pair};
use std::mem::{align_of, size_of};

#[test]
fn pair_layout_matches_std_mem() {
    assert_eq!(pair_layout(), (size_of::<Pair>(), align_of::<Pair>()));
    assert_eq!(align_of::<Pair>(), 4);
    assert_eq!(size_of::<Pair>(), 8);
}

#[test]
fn ffi_add_basic_and_negative() {
    assert_eq!(ffi_add(2, 3), 5);
    assert_eq!(ffi_add(-10, 4), -6);
    assert_eq!(ffi_add(0, 0), 0);
}

#[test]
fn sum_raw_null_and_zero_len() {
    unsafe {
        assert_eq!(sum_raw(std::ptr::null(), 3), None);
        let arr = [1, 2, 3];
        assert_eq!(sum_raw(arr.as_ptr(), 0), None);
    }
}

#[test]
fn sum_raw_values() {
    let arr = [1_i32, 2, 3, 4];
    unsafe {
        assert_eq!(sum_raw(arr.as_ptr(), 4), Some(10));
        assert_eq!(sum_raw(arr.as_ptr(), 2), Some(3));
    }
}

#[test]
fn vec_sum_macro_forms() {
    assert_eq!(vec_sum!(1, 2, 3), 6);
    assert_eq!(vec_sum!(10,), 10);
    assert_eq!(vec_sum!(7), 7);
}
