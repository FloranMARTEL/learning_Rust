use chapitre_25_authentification_securite::{
    create_jwt, decode_jwt, hash_password, role_allowed, verify_password,
};

#[test]
fn empty_password_hash_and_verify() {
    let hash = hash_password("").unwrap();
    assert_eq!(verify_password("", &hash), Ok(true));
    assert_eq!(verify_password("x", &hash), Ok(false));
}

#[test]
fn jwt_tampered_signature_is_rejected() {
    let secret = b"une-cle-tres-secrete";
    let token = create_jwt("u1", "user", secret, 7200).unwrap();
    let mut chars: Vec<char> = token.chars().collect();
    let sig_start = token.rfind('.').unwrap() + 1;
    chars[sig_start] = if chars[sig_start] == 'A' { 'B' } else { 'A' };
    let tampered: String = chars.into_iter().collect();
    assert!(decode_jwt(&tampered, secret).is_err());
}

#[test]
fn jwt_different_users_and_roles() {
    let secret = b"cle-pour-les-deux";
    let a = create_jwt("alice", "user", secret, 60).unwrap();
    let b = create_jwt("bob", "admin", secret, 60).unwrap();
    assert_ne!(a, b);
    assert_eq!(decode_jwt(&a, secret).unwrap().sub, "alice");
    assert_eq!(decode_jwt(&b, secret).unwrap().role, "admin");
}

#[test]
fn role_allowed_self_and_admin_variants() {
    assert!(!role_allowed("ADMIN", "user"));
    assert!(role_allowed("admin", "admin"));
    assert!(role_allowed("editor", "editor"));
    assert!(!role_allowed("editor", "admin"));
}
