use chapitre_12_modules_crates_workspaces::{compute, config, math, Config};

#[test]
fn config_parse_all_fields() {
    let cfg = config::parse("host=api.local\nport=9090\nverbose=true").unwrap();
    assert_eq!(
        cfg,
        Config {
            host: String::from("api.local"),
            port: 9090,
            verbose: true,
        }
    );
}

#[test]
fn config_parse_defaults_and_comments() {
    let cfg = config::parse("# rien\n\n").unwrap();
    assert_eq!(
        cfg,
        Config {
            host: String::from("localhost"),
            port: 8080,
            verbose: false,
        }
    );
}

#[test]
fn config_parse_ignores_blank_and_comment_lines() {
    let cfg =
        config::parse("\n  # host=ignore\nhost = db.local \nport= 5432 \nverbose=false\n").unwrap();
    assert_eq!(cfg.host, "db.local");
    assert_eq!(cfg.port, 5432);
    assert!(!cfg.verbose);
}

#[test]
fn config_parse_invalid_keys_and_lines() {
    assert!(config::parse("inconnu=1").is_err());
    assert!(config::parse("sans_egale").is_err());
    assert!(config::parse("host=").is_ok());
    assert!(config::parse("port=abc").is_err());
    assert!(config::parse("port=65536").is_err());
    assert!(config::parse("verbose=1").is_err());
    assert!(config::parse("verbose=True").is_err());
    assert!(config::parse("verbose=").is_err());
}

#[test]
fn config_parse_duplicate_keys_last_wins() {
    let cfg =
        config::parse("host=un\nhost=deux\nport=1\nport=2\nverbose=false\nverbose=true").unwrap();
    assert_eq!(cfg.host, "deux");
    assert_eq!(cfg.port, 2);
    assert!(cfg.verbose);
}

#[test]
fn math_mean_empty_and_values() {
    assert_eq!(math::mean(&[]), None);
    assert_eq!(math::mean(&[4.0]), Some(4.0));
    assert_eq!(math::mean(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
    assert_eq!(math::mean(&[-2.0, 2.0]), Some(0.0));
}

#[test]
fn math_gcd_cases() {
    assert_eq!(math::gcd(0, 0), 0);
    assert_eq!(math::gcd(12, 0), 12);
    assert_eq!(math::gcd(0, 12), 12);
    assert_eq!(math::gcd(12, 18), 6);
    assert_eq!(math::gcd(18, 12), 6);
    assert_eq!(math::gcd(17, 13), 1);
    assert_eq!(math::gcd(1_000_000, 250_000), 250_000);
}

#[test]
fn math_median_empty_and_odd() {
    assert_eq!(math::median(&[]), None);
    assert_eq!(math::median(&[7.0]), Some(7.0));
    assert_eq!(math::median(&[1.0, 3.0, 100.0]), Some(3.0));
}

#[test]
fn math_median_even() {
    assert_eq!(math::median(&[1.0, 2.0]), Some(1.5));
    assert_eq!(math::median(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
    assert_eq!(math::median(&[-10.0, 0.0, 5.0, 20.0]), Some(2.5));
}

#[test]
fn compute_matches_mean_independently_of_verbose() {
    let quiet = Config {
        host: String::from("a"),
        port: 1,
        verbose: false,
    };
    let loud = Config {
        host: String::from("a"),
        port: 1,
        verbose: true,
    };
    assert_eq!(compute(&quiet, &[]), None);
    assert_eq!(compute(&loud, &[]), None);
    assert_eq!(compute(&quiet, &[2.0, 4.0, 6.0]), Some(4.0));
    assert_eq!(compute(&loud, &[2.0, 4.0, 6.0]), Some(4.0));
}

#[test]
fn reexport_config_at_crate_root() {
    let cfg = Config {
        host: String::from("h"),
        port: 80,
        verbose: false,
    };
    assert_eq!(compute(&cfg, &[10.0, 20.0]), Some(15.0));
}
