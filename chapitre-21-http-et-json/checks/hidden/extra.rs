use chapitre_21_http_et_json::{
    parse_id_param, user_from_json, user_to_json, validate_create, ApiError, CreateUser, UserDto,
};
use serde_json::json;

#[test]
fn api_error_not_found_has_error_key_only() {
    let body = ApiError::NotFound.error_body();
    assert_eq!(body.as_object().map(|o| o.len()), Some(1));
    assert!(!body["error"].as_str().unwrap().is_empty());
}

#[test]
fn user_dto_serde_with_camel_case_fields() {
    let parsed: UserDto = serde_json::from_value(json!({
        "id": 3,
        "name": "Linus",
        "email": "l@example.org"
    }))
    .unwrap();
    assert_eq!(parsed.id, 3);
    assert_eq!(user_to_json(&parsed), r#"{"id":3,"name":"Linus","email":"l@example.org"}"#);
    assert!(user_from_json("{}").is_err());
}

#[test]
fn validate_create_edge_cases() {
    let only_at = CreateUser {
        name: "X".into(),
        email: "@".into(),
    };
    assert_eq!(validate_create(&only_at), Ok(()));

    let empty = CreateUser {
        name: "".into(),
        email: "".into(),
    };
    assert!(matches!(validate_create(&empty), Err(ApiError::BadRequest(_))));
}

#[test]
fn parse_id_param_overflow_and_whitespace() {
    assert!(matches!(
        parse_id_param("18446744073709551616"),
        Err(ApiError::BadRequest(_))
    ));
    assert!(matches!(
        parse_id_param(" 1"),
        Err(ApiError::BadRequest(_))
    ));
    assert_eq!(parse_id_param("18446744073709551615"), Ok(u64::MAX));
}
