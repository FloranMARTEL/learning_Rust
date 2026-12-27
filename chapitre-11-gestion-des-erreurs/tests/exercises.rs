use chapitre_11_gestion_des_erreurs::{
    divide, first_or_err, parse_positive_port, read_config, read_config_anyhow, ConfigError,
    ParseError,
};

#[test]
fn parse_positive_port_valid_boundaries() {
    assert_eq!(parse_positive_port("1"), Ok(1));
    assert_eq!(parse_positive_port("80"), Ok(80));
    assert_eq!(parse_positive_port("8080"), Ok(8080));
    assert_eq!(parse_positive_port("65535"), Ok(65535));
    assert_eq!(parse_positive_port(" 443 "), Ok(443));
}

#[test]
fn parse_positive_port_empty() {
    assert_eq!(parse_positive_port(""), Err(ParseError::Empty));
    assert_eq!(parse_positive_port("   "), Err(ParseError::Empty));
    assert_eq!(parse_positive_port("\t\n"), Err(ParseError::Empty));
}

#[test]
fn parse_positive_port_invalid_number() {
    assert_eq!(
        parse_positive_port("abc"),
        Err(ParseError::InvalidNumber(String::from("abc")))
    );
    assert_eq!(
        parse_positive_port("80.5"),
        Err(ParseError::InvalidNumber(String::from("80.5")))
    );
    assert_eq!(
        parse_positive_port("80+"),
        Err(ParseError::InvalidNumber(String::from("80+")))
    );
    assert_eq!(
        parse_positive_port(" 80x"),
        Err(ParseError::InvalidNumber(String::from(" 80x")))
    );
}

#[test]
fn parse_positive_port_out_of_range() {
    assert_eq!(parse_positive_port("0"), Err(ParseError::OutOfRange(0)));
    assert_eq!(parse_positive_port("-1"), Err(ParseError::OutOfRange(-1)));
    assert_eq!(
        parse_positive_port("65536"),
        Err(ParseError::OutOfRange(65536))
    );
    assert_eq!(
        parse_positive_port("999999"),
        Err(ParseError::OutOfRange(999999))
    );
}

#[test]
fn error_display_messages() {
    assert_eq!(ParseError::Empty.to_string(), "champ vide");
    assert_eq!(
        ParseError::InvalidNumber(String::from("abc")).to_string(),
        "nombre invalide : abc"
    );
    assert_eq!(ParseError::OutOfRange(0).to_string(), "hors bornes : 0");
    assert_eq!(
        ConfigError::MalformedLine(String::from("x=1")).to_string(),
        "ligne mal formee : x=1"
    );
    assert_eq!(
        ConfigError::from(ParseError::Empty).to_string(),
        "champ vide"
    );
}

#[test]
fn divide_valid_and_zero() {
    assert_eq!(divide(10.0, 2.0), Ok(5.0));
    assert_eq!(divide(-1.0, 4.0), Ok(-0.25));
    assert_eq!(divide(1.0, 0.0), Err(String::from("division par zero")));
    assert_eq!(divide(0.0, -0.0), Err(String::from("division par zero")));
}

#[test]
fn first_or_err_some_and_none() {
    assert_eq!(first_or_err(Some(42), "absent"), Ok(42));
    assert_eq!(
        first_or_err(Some(String::from("x")), "absent"),
        Ok(String::from("x"))
    );
    assert_eq!(first_or_err(None::<i32>, "absent"), Err("absent"));
}

#[test]
fn read_config_valid() {
    let input = "# serveur\nhost=localhost\nport=8080\n";
    assert_eq!(read_config(input), Ok((String::from("localhost"), 8080)));
}

#[test]
fn read_config_ignores_blank_and_comments() {
    let input = "\n  # commentaire\n   \n host = api.exemple.fr \n\nport=443\n# fin\n";
    assert_eq!(
        read_config(input),
        Ok((String::from("api.exemple.fr"), 443))
    );
}

#[test]
fn read_config_malformed_lines() {
    assert_eq!(
        read_config("sans_egale\nhost=a\nport=1"),
        Err(ConfigError::MalformedLine(String::from("sans_egale")))
    );
    assert_eq!(
        read_config("host=a\nport=1\ninconnu=42"),
        Err(ConfigError::MalformedLine(String::from("inconnu=42")))
    );
}

#[test]
fn read_config_missing_keys() {
    assert_eq!(
        read_config("port=80"),
        Err(ConfigError::MalformedLine(String::from("host manquant")))
    );
    assert_eq!(
        read_config("host=a"),
        Err(ConfigError::MalformedLine(String::from("port manquant")))
    );
    assert_eq!(
        read_config("# rien"),
        Err(ConfigError::MalformedLine(String::from("host manquant")))
    );
}

#[test]
fn read_config_port_errors_are_converted() {
    assert_eq!(
        read_config("host=a\nport="),
        Err(ConfigError::Parse(ParseError::Empty))
    );
    assert_eq!(
        read_config("host=a\nport=abc"),
        Err(ConfigError::Parse(ParseError::InvalidNumber(String::from(
            "abc"
        ))))
    );
    assert_eq!(
        read_config("host=a\nport=70000"),
        Err(ConfigError::Parse(ParseError::OutOfRange(70000)))
    );
}

#[test]
fn read_config_duplicate_keys_last_wins() {
    assert_eq!(
        read_config("host=un\nhost=deux\nport=80\nport=90"),
        Ok((String::from("deux"), 90))
    );
}

#[test]
fn read_config_anyhow_ok() {
    assert_eq!(
        read_config_anyhow("host=localhost\nport=8080").unwrap(),
        (String::from("localhost"), 8080)
    );
}

#[test]
fn read_config_anyhow_error_chain() {
    let err = read_config_anyhow("host=a\nport=0").unwrap_err();
    let chain = format!("{err:#}");
    assert!(chain.contains("configuration invalide"), "{chain}");
    assert!(chain.contains("hors bornes : 0"), "{chain}");

    let err = read_config_anyhow("inconnu=1").unwrap_err();
    let chain = format!("{err:#}");
    assert!(chain.contains("configuration invalide"), "{chain}");
    assert!(chain.contains("ligne mal formee : inconnu=1"), "{chain}");
}
