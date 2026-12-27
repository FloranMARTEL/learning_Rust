use chapitre_21_http_et_json::{
    parse_id_param, user_from_json, user_to_json, validate_create, ApiError, CreateUser, UserDto,
};
use serde_json::json;

#[test]
fn user_json_roundtrip() {
    let user = UserDto {
        id: 7,
        name: "Ada".into(),
        email: "ada@example.com".into(),
    };
    let s = user_to_json(&user);
    assert_eq!(s, r#"{"id":7,"name":"Ada","email":"ada@example.com"}"#);
    assert_eq!(user_from_json(&s).unwrap(), user);
}

#[test]
fn user_from_json_rejects_invalid() {
    assert!(user_from_json(r#"{"id":"7","name":"Ada","email":"a@b"}"#).is_err());
    assert!(user_from_json("not json").is_err());
}

#[test]
fn api_error_status_and_body() {
    assert_eq!(ApiError::BadRequest("champ vide".into()).status_code(), 400);
    assert_eq!(ApiError::NotFound.status_code(), 404);
    assert_eq!(ApiError::Conflict("email existe".into()).status_code(), 409);

    assert_eq!(
        ApiError::BadRequest("champ vide".into()).error_body(),
        json!({"error": "champ vide"})
    );
    assert!(ApiError::NotFound.error_body()["error"].as_str().is_some());
    assert_eq!(
        ApiError::Conflict("email existe".into()).error_body(),
        json!({"error": "email existe"})
    );
}

#[test]
fn validate_create_accepts_valid_input() {
    let input = CreateUser {
        name: "Grace".into(),
        email: "grace@example.com".into(),
    };
    assert_eq!(validate_create(&input), Ok(()));
}

#[test]
fn validate_create_rejects_bad_input() {
    let empty_name = CreateUser {
        name: "   ".into(),
        email: "ok@example.com".into(),
    };
    assert!(matches!(
        validate_create(&empty_name),
        Err(ApiError::BadRequest(_))
    ));

    let bad_email = CreateUser {
        name: "Grace".into(),
        email: "sans-arobase".into(),
    };
    assert!(matches!(
        validate_create(&bad_email),
        Err(ApiError::BadRequest(_))
    ));
}

#[test]
fn parse_id_param_valid_and_invalid() {
    assert_eq!(parse_id_param("1"), Ok(1));
    assert_eq!(parse_id_param("42"), Ok(42));
    assert!(matches!(parse_id_param("0"), Err(ApiError::BadRequest(_))));
    assert!(matches!(
        parse_id_param("abc"),
        Err(ApiError::BadRequest(_))
    ));
    assert!(matches!(parse_id_param("-3"), Err(ApiError::BadRequest(_))));
}
