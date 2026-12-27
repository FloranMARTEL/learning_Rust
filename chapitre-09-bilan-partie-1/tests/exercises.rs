use chapitre_09_bilan_partie_1::{
    count_by_level, error_messages, levels_summary, parse_line, Level, LogEntry,
};

#[test]
fn parse_line_three_valid_levels() {
    assert_eq!(
        parse_line("INFO: demarrage"),
        Some(LogEntry {
            level: Level::Info,
            message: String::from("demarrage"),
        })
    );
    assert_eq!(
        parse_line("WARN: disque presque plein"),
        Some(LogEntry {
            level: Level::Warn,
            message: String::from("disque presque plein"),
        })
    );
    assert_eq!(
        parse_line("ERROR: echec"),
        Some(LogEntry {
            level: Level::Error,
            message: String::from("echec"),
        })
    );
}

#[test]
fn parse_line_preserves_message_content() {
    assert_eq!(
        parse_line("ERROR: code: 500; detail: timeout"),
        Some(LogEntry {
            level: Level::Error,
            message: String::from("code: 500; detail: timeout"),
        })
    );
    assert_eq!(
        parse_line("INFO:  deux espaces"),
        Some(LogEntry {
            level: Level::Info,
            message: String::from(" deux espaces"),
        })
    );
    assert_eq!(
        parse_line("WARN:  "),
        Some(LogEntry {
            level: Level::Warn,
            message: String::from(" "),
        })
    );
}

#[test]
fn parse_line_invalid_prefixes_and_empty_message() {
    assert_eq!(parse_line(""), None);
    assert_eq!(parse_line("INFO:"), None);
    assert_eq!(parse_line("INFO: "), None);
    assert_eq!(parse_line("WARN: "), None);
    assert_eq!(parse_line("ERROR: "), None);
    assert_eq!(parse_line("INFO:msg"), None);
    assert_eq!(parse_line(" info: msg"), None);
    assert_eq!(parse_line("DEBUG: msg"), None);
    assert_eq!(parse_line("INFO : msg"), None);
    assert_eq!(parse_line("FATAL: msg"), None);
}

#[test]
fn parse_line_unicode_and_trailing_newline() {
    assert_eq!(
        parse_line("INFO: café ☕"),
        Some(LogEntry {
            level: Level::Info,
            message: String::from("café ☕"),
        })
    );
    assert_eq!(
        parse_line("ERROR: echec\n"),
        Some(LogEntry {
            level: Level::Error,
            message: String::from("echec\n"),
        })
    );
}

#[test]
fn count_by_level_empty_and_all_valid() {
    assert_eq!(count_by_level(&[]), (0, 0, 0));
    assert_eq!(
        count_by_level(&["INFO: a", "WARN: b", "ERROR: c"]),
        (1, 1, 1)
    );
    assert_eq!(
        count_by_level(&["INFO: a", "INFO: b", "INFO: c"]),
        (3, 0, 0)
    );
}

#[test]
fn count_by_level_ignores_invalid_lines() {
    let lines = [
        "INFO: ok",
        "",
        "DEBUG: ignore",
        "WARN: ",
        "WARN: attention",
        "ERROR: boom",
        "not a log",
        "ERROR: ",
    ];
    assert_eq!(count_by_level(&lines), (1, 1, 1));
}

#[test]
fn error_messages_in_order() {
    assert!(error_messages(&[]).is_empty());
    assert_eq!(
        error_messages(&[
            "INFO: debut",
            "ERROR: premier",
            "WARN: attention",
            "ERROR: deuxieme",
            "ERROR: ",
            "ERROR: troisieme: detail",
        ]),
        vec!["premier", "deuxieme", "troisieme: detail"]
    );
}

#[test]
fn error_messages_only_non_error() {
    assert_eq!(
        error_messages(&["INFO: a", "WARN: b", "DEBUG: c"]),
        Vec::<String>::new()
    );
}

#[test]
fn levels_summary_empty_and_mixed() {
    assert_eq!(levels_summary(&[]), "INFO=0 WARN=0 ERROR=0");
    assert_eq!(
        levels_summary(&["INFO: a", "WARN: b", "ERROR: c", "INFO: d", "invalide"]),
        "INFO=2 WARN=1 ERROR=1"
    );
}

#[test]
fn levels_summary_matches_count_by_level() {
    let lines = [
        "INFO: un",
        "ERROR: deux",
        "ERROR: trois",
        "WARN: quatre",
        "INFO: ",
        "WARN: cinq",
    ];
    let (i, w, e) = count_by_level(&lines);
    assert_eq!(
        levels_summary(&lines),
        format!("INFO={i} WARN={w} ERROR={e}")
    );
    assert_eq!(levels_summary(&lines), "INFO=1 WARN=2 ERROR=2");
}
