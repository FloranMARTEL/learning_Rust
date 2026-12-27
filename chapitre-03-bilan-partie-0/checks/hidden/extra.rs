use chapitre_03_bilan_partie_0::{analyze, stats, temperature_report, Report};

#[test]
fn analyze_only_crlf_separators_and_decomposed_accent() {
    assert_eq!(
        analyze("\r\n\r\n"),
        Report {
            lines: 2,
            words: 0,
            chars: 4,
            longest_line: 0,
        }
    );
    assert_eq!(
        analyze("e\u{301}"),
        Report {
            lines: 1,
            words: 1,
            chars: 2,
            longest_line: 2,
        }
    );
}

#[test]
fn analyze_longest_line_not_first_nor_last() {
    assert_eq!(
        analyze("x\nun deux trois quatre\ny"),
        Report {
            lines: 3,
            words: 6,
            chars: 24,
            longest_line: 20,
        }
    );
}

#[test]
fn report_format_large_values() {
    let report = Report {
        lines: 12_345,
        words: 67_890,
        chars: 1_000_000,
        longest_line: 4_321,
    };
    assert_eq!(
        report.format(),
        "lignes=12345 mots=67890 chars=1000000 max=4321"
    );
}

#[test]
fn stats_all_non_finite_mixed_with_finite_and_duplicates() {
    assert_eq!(
        stats(&[f64::NAN, -0.0, 0.0, f64::INFINITY, f64::NEG_INFINITY]),
        Some((-0.0, 0.0))
    );
    assert_eq!(stats(&[-100.0, -100.0, f64::NAN]), Some((-100.0, -100.0)));
}

#[test]
fn temperature_report_only_nan_and_single_negative() {
    assert_eq!(temperature_report(&[f64::NAN, f64::NAN]), None);
    assert_eq!(
        temperature_report(&[-273.15]),
        Some("min=-459.7 max=-459.7".to_string())
    );
}

#[test]
fn temperature_report_one_decimal_rounding() {
    assert_eq!(
        temperature_report(&[0.05, 0.15]),
        Some("min=32.1 max=32.3".to_string())
    );
}
