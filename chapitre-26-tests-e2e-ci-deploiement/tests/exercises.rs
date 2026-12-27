use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chapitre_26_tests_e2e_ci_deploiement::{app, body_json};
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_json_status_ok() {
    let resp = app()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(body_json(resp).await, json!({"status": "ok"}));
}

#[tokio::test]
async fn echo_returns_same_json() {
    let payload = json!({"name": "Ada", "age": 36, "active": true});
    let req = Request::builder()
        .method("POST")
        .uri("/echo")
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap();
    let resp = app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(body_json(resp).await, payload);
}

#[tokio::test]
async fn version_matches_cargo_pkg_version() {
    let resp = app()
        .oneshot(
            Request::builder()
                .uri("/version")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        body_json(resp).await,
        json!({"version": env!("CARGO_PKG_VERSION")})
    );
}
