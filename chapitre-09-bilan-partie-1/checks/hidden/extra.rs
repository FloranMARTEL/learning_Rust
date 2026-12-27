use chapitre_09_bilan_partie_1::{
    count_by_level, error_messages, levels_summary, parse_line, Level, LogEntry,
};

#[test]
fn parse_line_colon_inside_message_and_whitespace_only() {
    let entry = parse_line("WARN: a: b: c").unwrap();
    assert_eq!(entry.level, Level::Warn);
    assert_eq!(entry.message, "a: b: c");
    assert_eq!(
        parse_line("ERROR:    "),
        Some(LogEntry {
            level: Level::Error,
            message: String::from("   "),
        })
    );
}

#[test]
fn parse_line_case_and_separator_strictness() {
    for line in [
        "info: msg",
        "Warn: msg",
        "error: msg",
        "INFO : msg",
        "INFO:msg",
        "INFO",
        "INFO:",
        " INFO: msg",
        "INFO:  ",
    ] {
        assert!(parse_line(line).is_none(), "ligne : {line:?}");
    }
}

#[test]
fn count_by_level_large_mixed_batch() {
    let lines = [
        "INFO: a", "INFO: b", "WARN: c", "ERROR: d", "ERROR: e", "ERROR: f", "INFO: ", "debug: x",
        "WARN: g", "ERROR: ", "ERROR: h",
    ];
    assert_eq!(count_by_level(&lines), (2, 2, 3));
    assert_eq!(levels_summary(&lines), "INFO=2 WARN=2 ERROR=3");
    assert_eq!(error_messages(&lines), vec!["d", "e", "f", "h"]);
}

#[test]
fn error_messages_unicode_and_order_preservation() {
    let lines = [
        "ERROR: échec 1",
        "INFO: ok",
        "ERROR: échec 2 🦀",
        "ERROR: échec 3",
    ];
    assert_eq!(
        error_messages(&lines),
        vec!["échec 1", "échec 2 🦀", "échec 3"]
    );
}

#[test]
fn level_copy_and_log_entry_clone_equality() {
    let entry = parse_line("INFO: test").unwrap();
    let level = entry.level;
    let copy = level;
    assert_eq!(level, copy);
    assert_eq!(entry.clone(), entry);
    assert_eq!(levels_summary(&["INFO: test"]), "INFO=1 WARN=0 ERROR=0");
}
