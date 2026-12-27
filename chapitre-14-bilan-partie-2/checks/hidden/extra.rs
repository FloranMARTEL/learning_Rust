use chapitre_14_bilan_partie_2::{parse_metrics, Metric, Report, ReportError};

#[test]
fn report_error_equality_and_debug() {
    assert_eq!(ReportError::Empty, ReportError::Empty);
    assert_ne!(ReportError::Empty, ReportError::Overflow);
    assert_ne!(
        ReportError::InvalidValue(String::from("a")),
        ReportError::InvalidValue(String::from("b"))
    );
    assert!(format!("{:?}", ReportError::Overflow).contains("Overflow"));
}

#[test]
fn report_new_preserves_title_and_clone() {
    let r = Report::new("  Titre  ").unwrap();
    assert_eq!(r.title, "  Titre  ");
    assert_eq!(r.clone(), r);
    assert_eq!(r.render(), "#   Titre  \nmoyenne=NA");
}

#[test]
fn report_add_metric_check_order() {
    let mut r = Report::new("T").unwrap();
    for i in 0..1000 {
        r.add_metric("m", i as f64).unwrap();
    }
    assert_eq!(r.add_metric("", 1.0), Err(ReportError::Empty));
    assert_eq!(
        r.add_metric("x", f64::NAN),
        Err(ReportError::InvalidValue(String::from("NaN")))
    );
    assert_eq!(r.add_metric("x", 1.0), Err(ReportError::Overflow));
}

#[test]
fn report_average_negative_and_zero() {
    let mut r = Report::new("T").unwrap();
    r.add_metric("a", -4.0).unwrap();
    r.add_metric("b", 0.0).unwrap();
    r.add_metric("c", 4.0).unwrap();
    assert_eq!(r.average(), Some(0.0));
}

#[test]
fn report_render_rounding_and_average() {
    let mut r = Report::new("T").unwrap();
    r.add_metric("x", -1.5).unwrap();
    r.add_metric("y", 2.0).unwrap();
    assert_eq!(r.render(), "# T\nx=-1.50\ny=2.00\nmoyenne=0.25");
}

#[test]
fn parse_metrics_value_with_equals_and_spaces() {
    let report = parse_metrics("Titre\n a = 1.25 \n b = 2.5 \n").unwrap();
    assert_eq!(
        report.metrics,
        vec![
            Metric {
                name: String::from("a"),
                value: 1.25,
            },
            Metric {
                name: String::from("b"),
                value: 2.5,
            },
        ]
    );
}

#[test]
fn parse_metrics_only_title_renders_na() {
    let report = parse_metrics("Seul le titre\n").unwrap();
    assert_eq!(report.metrics.len(), 0);
    assert_eq!(report.render(), "# Seul le titre\nmoyenne=NA");
}

#[test]
fn parse_metrics_non_finite_are_rejected_by_add_metric() {
    for raw in ["inf", "-inf", "NaN", "infinity"] {
        let input = format!("Titre\nx={raw}\n");
        let err = parse_metrics(&input).unwrap_err();
        assert!(
            matches!(err, ReportError::InvalidValue(_)),
            "{input} -> {err:?}"
        );
    }
}
