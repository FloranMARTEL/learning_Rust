use chapitre_03_bilan_partie_0::{analyze, stats, temperature_report, Report};

#[test]
fn analyze_empty_and_only_newline() {
    assert_eq!(
        analyze(""),
        Report {
            lines: 0,
            words: 0,
            chars: 0,
            longest_line: 0,
        }
    );
    assert_eq!(
        analyze("\n"),
        Report {
            lines: 1,
            words: 0,
            chars: 1,
            longest_line: 0,
        }
    );
}

#[test]
fn analyze_single_line() {
    assert_eq!(
        analyze("rust"),
        Report {
            lines: 1,
            words: 1,
            chars: 4,
            longest_line: 4,
        }
    );
}

#[test]
fn analyze_multiline_and_longest_line() {
    assert_eq!(
        analyze("a\nbbbbb\nc"),
        Report {
            lines: 3,
            words: 3,
            chars: 9,
            longest_line: 5,
        }
    );
}

#[test]
fn analyze_crlf_tabs_and_unicode() {
    assert_eq!(
        analyze("ab\tcd\r\n🦀"),
        Report {
            lines: 2,
            words: 3,
            chars: 8,
            longest_line: 5,
        }
    );
    assert_eq!(
        analyze("é\r\n🦀🦀"),
        Report {
            lines: 2,
            words: 2,
            chars: 5,
            longest_line: 2,
        }
    );
}

#[test]
fn analyze_blank_lines() {
    assert_eq!(
        analyze("  \n \t \n"),
        Report {
            lines: 2,
            words: 0,
            chars: 7,
            longest_line: 3,
        }
    );
}

#[test]
fn report_format_exact_layout() {
    let report = Report {
        lines: 3,
        words: 5,
        chars: 42,
        longest_line: 17,
    };
    assert_eq!(report.format(), "lignes=3 mots=5 chars=42 max=17");
    assert_eq!(
        Report {
            lines: 0,
            words: 0,
            chars: 0,
            longest_line: 0,
        }
        .format(),
        "lignes=0 mots=0 chars=0 max=0"
    );
}

#[test]
fn report_format_from_analyze() {
    assert_eq!(
        analyze("a\nbbbbb\nc").format(),
        "lignes=3 mots=3 chars=9 max=5"
    );
}

#[test]
fn stats_empty_and_non_finite_only_return_none() {
    assert_eq!(stats(&[]), None);
    assert_eq!(stats(&[f64::NAN]), None);
    assert_eq!(stats(&[f64::INFINITY, f64::NEG_INFINITY]), None);
}

#[test]
fn stats_nominal_min_max() {
    assert_eq!(stats(&[3.0, 1.0, 2.0]), Some((1.0, 3.0)));
    assert_eq!(stats(&[-5.5, 0.0, 2.25]), Some((-5.5, 2.25)));
    assert_eq!(stats(&[7.0, 7.0]), Some((7.0, 7.0)));
}

#[test]
fn stats_ignores_nan_and_infinities() {
    assert_eq!(
        stats(&[f64::NAN, 4.0, f64::INFINITY, -2.0, f64::NEG_INFINITY]),
        Some((-2.0, 4.0))
    );
    assert_eq!(stats(&[f64::NAN, 9.0]), Some((9.0, 9.0)));
}

#[test]
fn temperature_report_no_finite_value() {
    assert_eq!(temperature_report(&[]), None);
    assert_eq!(temperature_report(&[f64::NAN, f64::INFINITY]), None);
    assert_eq!(temperature_report(&[f64::NEG_INFINITY]), None);
}

#[test]
fn temperature_report_single_and_reference_values() {
    assert_eq!(
        temperature_report(&[0.0]),
        Some("min=32.0 max=32.0".to_string())
    );
    assert_eq!(
        temperature_report(&[0.0, 100.0]),
        Some("min=32.0 max=212.0".to_string())
    );
    assert_eq!(
        temperature_report(&[-40.0, 0.0, 37.0, 100.0]),
        Some("min=-40.0 max=212.0".to_string())
    );
}

#[test]
fn temperature_report_filters_non_finite_and_formats_one_decimal() {
    assert_eq!(
        temperature_report(&[f64::NAN, -10.0, f64::INFINITY, 10.0]),
        Some("min=14.0 max=50.0".to_string())
    );
    assert_eq!(
        temperature_report(&[21.0, 1.0, f64::NEG_INFINITY]),
        Some("min=33.8 max=69.8".to_string())
    );
}
