use chapitre_28_bilan_final::{checklist_score, readiness};

#[test]
fn checklist_score_empty_and_mixed() {
    assert_eq!(checklist_score(&[]), (0, 0));
    assert_eq!(checklist_score(&[true, false, true, true]), (3, 4));
    assert_eq!(checklist_score(&[false, false]), (0, 2));
    assert_eq!(checklist_score(&[true; 10]), (10, 10));
}

#[test]
fn readiness_zero_total() {
    assert_eq!(readiness(0, 0), "a consolider");
    assert_eq!(readiness(5, 0), "a consolider");
}

#[test]
fn readiness_thresholds() {
    assert_eq!(readiness(8, 10), "pret");
    assert_eq!(readiness(9, 10), "pret");
    assert_eq!(readiness(10, 10), "pret");
    assert_eq!(readiness(5, 10), "en progression");
    assert_eq!(readiness(7, 10), "en progression");
    assert_eq!(readiness(4, 10), "a consolider");
    assert_eq!(readiness(0, 10), "a consolider");
}

#[test]
fn checklist_then_readiness() {
    let answers = [true, true, true, true, true, true, true, true, false, false];
    let (score, total) = checklist_score(&answers);
    assert_eq!((score, total), (8, 10));
    assert_eq!(readiness(score, total), "pret");
}
