use chapitre_11_gestion_des_erreurs::{
    divide, first_or_err, parse_positive_port, read_config, read_config_anyhow, ConfigError,
    ParseError,
};

#[test]
fn parse_positive_port_i64_limits_and_overflow() {
    assert_eq!(
        parse_positive_port(&i64::MIN.to_string()),
        Err(ParseError::OutOfRange(i64::MIN))
    );
    assert_eq!(
        parse_positive_port(&i64::MAX.to_string()),
        Err(ParseError::OutOfRange(i64::MAX))
    );
    assert_eq!(
        parse_positive_port("999999999999999999999999999999"),
        Err(ParseError::InvalidNumber(String::from(
            "999999999999999999999999999999"
        )))
    );
}

#[test]
fn parse_positive_port_unicode_and_whitespace_inside() {
    assert_eq!(
        parse_positive_port("4 2"),
        Err(ParseError::InvalidNumber(String::from("4 2")))
    );
    assert_eq!(
        parse_positive_port("é"),
        Err(ParseError::InvalidNumber(String::from("é")))
    );
    assert_eq!(parse_positive_port("\n 80 \r\n"), Ok(80));
}

#[test]
fn divide_special_floats() {
    assert_eq!(divide(0.0, 1.0), Ok(0.0));
    assert_eq!(divide(f64::INFINITY, 2.0), Ok(f64::INFINITY));
    assert_eq!(divide(1.0, 0.0), Err(String::from("division par zero")));
}

#[test]
fn first_or_err_preserves_static_message() {
    assert_eq!(first_or_err(Some(0_u8), "vide"), Ok(0));
    assert_eq!(first_or_err(None::<String>, "vide"), Err("vide"));
    assert_eq!(
        first_or_err(None::<Vec<i32>>, "aucun element"),
        Err("aucun element")
    );
}

#[test]
fn read_config_value_contains_equals_and_spaces() {
    let input = "host = a=b=c\nport = 65535\n";
    assert_eq!(read_config(input), Ok((String::from("a=b=c"), 65535)));
}

#[test]
fn read_config_comments_with_leading_spaces_and_trailing_content() {
    let input = "   # host=ignore\nhost=ok\nport=1 # commentaire non ignore\n";
    assert_eq!(
        read_config(input),
        Err(ConfigError::Parse(ParseError::InvalidNumber(String::from(
            "1 # commentaire non ignore"
        ))))
    );
}

#[test]
fn read_config_comment_line_without_hash_after_key() {
    let input = "host=ok\n#port=80\nport=22";
    assert_eq!(read_config(input), Ok((String::from("ok"), 22)));
}

#[test]
fn read_config_anyhow_all_error_kinds() {
    for (input, cause) in [
        ("host=a\nport=", "champ vide"),
        ("host=a\nport=abc", "nombre invalide : abc"),
        ("host=a\nport=0", "hors bornes : 0"),
        ("host=a\nport=99\nbad", "ligne mal formee : bad"),
        ("port=80", "host manquant"),
    ] {
        let err = read_config_anyhow(input).unwrap_err();
        let chain = format!("{err:#}");
        assert!(chain.contains("configuration invalide"), "{chain}");
        assert!(chain.contains(cause), "{chain}");
    }
}
