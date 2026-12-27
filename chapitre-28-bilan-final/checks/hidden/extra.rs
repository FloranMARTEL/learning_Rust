use chapitre_28_bilan_final::{checklist_score, readiness};

#[test]
fn readiness_exact_boundaries() {
    assert_eq!(readiness(80, 100), "pret");
    assert_eq!(readiness(79, 100), "en progression");
    assert_eq!(readiness(50, 100), "en progression");
    assert_eq!(readiness(49, 100), "a consolider");
    assert_eq!(readiness(4, 5), "pret");
    assert_eq!(readiness(2, 4), "en progression");
    assert_eq!(readiness(1, 3), "a consolider");
}

#[test]
fn checklist_all_false_and_single_true() {
    assert_eq!(checklist_score(&[false; 7]), (0, 7));
    assert_eq!(checklist_score(&[true]), (1, 1));
    let (score, total) = checklist_score(&[true]);
    assert_eq!(readiness(score, total), "a consolider");
}

#[test]
fn readiness_more_than_20_answers() {
    let answers = vec![true; 17];
    let mut answers = answers;
    answers.extend(std::iter::repeat(false).take(4));
    let (score, total) = checklist_score(&answers);
    assert_eq!((score, total), (17, 21));
    assert_eq!(readiness(score, total), "pret");
}
