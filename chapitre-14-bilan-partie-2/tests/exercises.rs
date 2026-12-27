use chapitre_14_bilan_partie_2::{parse_metrics, Metric, Report, ReportError};

#[test]
fn report_error_display() {
    assert_eq!(ReportError::Empty.to_string(), "champ vide");
    assert_eq!(
        ReportError::InvalidValue(String::from("abc")).to_string(),
        "valeur invalide : abc"
    );
    assert_eq!(ReportError::Overflow.to_string(), "trop de metriques");
}

#[test]
fn report_new_valid_and_empty() {
    assert_eq!(
        Report::new("Ventes"),
        Ok(Report {
            title: String::from("Ventes"),
            metrics: Vec::new(),
        })
    );
    assert_eq!(Report::new(""), Err(ReportError::Empty));
    assert_eq!(Report::new("   \t "), Err(ReportError::Empty));
}

#[test]
fn report_add_metric_valid() {
    let mut r = Report::new("Test").unwrap();
    assert_eq!(r.add_metric("cpu", 12.5), Ok(()));
    assert_eq!(r.add_metric(" ram ", 4.0), Ok(()));
    assert_eq!(
        r.metrics,
        vec![
            Metric {
                name: String::from("cpu"),
                value: 12.5,
            },
            Metric {
                name: String::from(" ram "),
                value: 4.0,
            },
        ]
    );
}

#[test]
fn report_add_metric_empty_and_non_finite() {
    let mut r = Report::new("Test").unwrap();
    assert_eq!(r.add_metric("", 1.0), Err(ReportError::Empty));
    assert_eq!(r.add_metric("  ", 1.0), Err(ReportError::Empty));
    assert_eq!(
        r.add_metric("x", f64::NAN),
        Err(ReportError::InvalidValue(String::from("NaN")))
    );
    assert_eq!(
        r.add_metric("x", f64::INFINITY),
        Err(ReportError::InvalidValue(String::from("inf")))
    );
    assert_eq!(
        r.add_metric("x", f64::NEG_INFINITY),
        Err(ReportError::InvalidValue(String::from("-inf")))
    );
    assert!(r.metrics.is_empty());
}

#[test]
fn report_add_metric_overflow() {
    let mut r = Report::new("Gros").unwrap();
    for i in 0..1000 {
        assert_eq!(r.add_metric("m", i as f64), Ok(()));
    }
    assert_eq!(r.add_metric("m", 1000.0), Err(ReportError::Overflow));
    assert_eq!(r.metrics.len(), 1000);
}

#[test]
fn report_average() {
    let mut r = Report::new("Moy").unwrap();
    assert_eq!(r.average(), None);
    r.add_metric("a", 2.0).unwrap();
    assert_eq!(r.average(), Some(2.0));
    r.add_metric("b", 4.0).unwrap();
    assert_eq!(r.average(), Some(3.0));
}

#[test]
fn report_render_empty() {
    let r = Report::new("Vide").unwrap();
    assert_eq!(r.render(), "# Vide\nmoyenne=NA");
}

#[test]
fn report_render_with_metrics() {
    let mut r = Report::new("Mesures").unwrap();
    r.add_metric("cpu", 12.3456).unwrap();
    r.add_metric("mem", 2.0).unwrap();
    assert_eq!(r.render(), "# Mesures\ncpu=12.35\nmem=2.00\nmoyenne=7.17");
}

#[test]
fn parse_metrics_basic() {
    let report = parse_metrics("Rapport\na=1\nb=2.5\n").unwrap();
    assert_eq!(report.title, "Rapport");
    assert_eq!(
        report.metrics,
        vec![
            Metric {
                name: String::from("a"),
                value: 1.0,
            },
            Metric {
                name: String::from("b"),
                value: 2.5,
            },
        ]
    );
}

#[test]
fn parse_metrics_ignores_blank_lines() {
    let report = parse_metrics("Titre\n\n  \na=3\n\n").unwrap();
    assert_eq!(report.metrics.len(), 1);
    assert_eq!(report.average(), Some(3.0));
}

#[test]
fn parse_metrics_empty_title_and_invalid_values() {
    assert_eq!(parse_metrics(""), Err(ReportError::Empty));
    assert_eq!(parse_metrics("   "), Err(ReportError::Empty));
    assert_eq!(
        parse_metrics("Titre\na=abc"),
        Err(ReportError::InvalidValue(String::from("abc")))
    );
    assert_eq!(
        parse_metrics("Titre\nsans_egale"),
        Err(ReportError::InvalidValue(String::from("sans_egale")))
    );
    assert_eq!(
        parse_metrics("Titre\n=1"),
        Err(ReportError::InvalidValue(String::from("=1")))
    );
    assert_eq!(
        parse_metrics("Titre\na=NaN"),
        Err(ReportError::InvalidValue(String::from("NaN")))
    );
}

#[test]
fn parse_metrics_uses_add_metric_validation() {
    let mut input = String::from("Titre\n");
    for i in 0..1000 {
        input.push_str(&format!("m{i}=1.0\n"));
    }
    let report = parse_metrics(&input).unwrap();
    assert_eq!(report.metrics.len(), 1000);
    input.push_str("extra=1.0\n");
    assert_eq!(parse_metrics(&input), Err(ReportError::Overflow));
}
