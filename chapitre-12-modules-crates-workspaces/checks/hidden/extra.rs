use chapitre_12_modules_crates_workspaces::{compute, config, math, Config};

#[test]
fn config_parse_port_boundaries() {
    assert_eq!(config::parse("port=0").unwrap().port, 0);
    assert_eq!(config::parse("port=65535").unwrap().port, 65535);
    assert!(config::parse("port=-1").is_err());
    assert!(config::parse("port=+80").is_ok());
}

#[test]
fn config_parse_value_with_equals_and_whitespace() {
    let cfg = config::parse("host=a=b=c\nport\t=\t80\nverbose = true").unwrap();
    assert_eq!(cfg.host, "a=b=c");
    assert_eq!(cfg.port, 80);
    assert!(cfg.verbose);
}

#[test]
fn config_parse_partial_overrides() {
    let cfg = config::parse("verbose=true").unwrap();
    assert_eq!(cfg.host, "localhost");
    assert_eq!(cfg.port, 8080);
    assert!(cfg.verbose);

    let cfg = config::parse("host=only").unwrap();
    assert_eq!(cfg.host, "only");
    assert_eq!(cfg.port, 8080);
    assert!(!cfg.verbose);
}

#[test]
fn math_mean_single_large_and_negative() {
    assert_eq!(math::mean(&[f64::MAX]), Some(f64::MAX));
    assert_eq!(math::mean(&[-5.0, -10.0]), Some(-7.5));
}

#[test]
fn math_gcd_large_and_coprime() {
    assert_eq!(math::gcd(u64::MAX, 0), u64::MAX);
    assert_eq!(math::gcd(0, u64::MAX), u64::MAX);
    assert_eq!(math::gcd(u64::MAX, u64::MAX), u64::MAX);
    assert_eq!(math::gcd(1, u64::MAX), 1);
    assert_eq!(math::gcd(48, 180), 12);
}

#[test]
fn math_median_repeated_values() {
    assert_eq!(math::median(&[5.0, 5.0]), Some(5.0));
    assert_eq!(math::median(&[5.0, 5.0, 5.0]), Some(5.0));
    assert_eq!(math::median(&[-1.0, -1.0, 0.0, 2.0]), Some(-0.5));
}

#[test]
fn compute_with_parsed_config() {
    let cfg = config::parse("host=local\nport=1\nverbose=true").unwrap();
    assert_eq!(compute(&cfg, &[1.0, 3.0, 5.0]), Some(3.0));
    assert_eq!(
        compute(&cfg, &[1.0, 3.0, 5.0]),
        math::mean(&[1.0, 3.0, 5.0])
    );
}

#[test]
fn public_fields_are_mutable_and_cloneable() {
    let mut cfg = Config {
        host: String::from("a"),
        port: 80,
        verbose: false,
    };
    let copy = cfg.clone();
    cfg.port = 443;
    assert_eq!(copy.port, 80);
    assert_eq!(cfg.port, 443);
}
