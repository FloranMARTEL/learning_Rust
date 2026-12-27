use chapitre_25_authentification_securite::{
    create_jwt, decode_jwt, hash_password, role_allowed, verify_password,
};
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> usize {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
}

#[test]
fn hash_and_verify_password() {
    let hash = hash_password("correct horse battery staple").unwrap();
    assert_ne!(hash, "correct horse battery staple");
    assert!(hash.starts_with("$argon2"));
    assert_eq!(
        verify_password("correct horse battery staple", &hash),
        Ok(true)
    );
    assert_eq!(verify_password("mauvais mot de passe", &hash), Ok(false));
}

#[test]
fn hash_uses_random_salt() {
    let a = hash_password("identique").unwrap();
    let b = hash_password("identique").unwrap();
    assert_ne!(a, b);
    assert_eq!(verify_password("identique", &a), Ok(true));
    assert_eq!(verify_password("identique", &b), Ok(true));
}

#[test]
fn verify_password_rejects_invalid_hash() {
    assert!(verify_password("secret", "pas-un-hash").is_err());
}

#[test]
fn jwt_roundtrip() {
    let secret = b"cle-de-test-longue-et-secrete";
    let before = now();
    let token = create_jwt("user-42", "admin", secret, 3600).unwrap();
    let claims = decode_jwt(&token, secret).unwrap();
    assert_eq!(claims.sub, "user-42");
    assert_eq!(claims.role, "admin");
    assert!(claims.exp >= before + 3600);
}

#[test]
fn jwt_wrong_secret_is_rejected() {
    let token = create_jwt("u1", "user", b"secret-a", 3600).unwrap();
    assert!(decode_jwt(&token, b"secret-b").is_err());
}

#[test]
fn jwt_malformed_token_is_rejected() {
    assert!(decode_jwt("pas.un.jwt", b"secret").is_err());
    assert!(decode_jwt("", b"secret").is_err());
}

#[test]
fn role_allowed_matrix() {
    assert!(role_allowed("admin", "admin"));
    assert!(role_allowed("admin", "user"));
    assert!(role_allowed("admin", "nimportequoi"));
    assert!(role_allowed("user", "user"));
    assert!(!role_allowed("user", "admin"));
    assert!(!role_allowed("user", "moderator"));
    assert!(!role_allowed("", "user"));
}
