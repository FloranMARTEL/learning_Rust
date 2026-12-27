use axum::{body::Body, http::{Request, StatusCode}};
use chapitre_26_tests_e2e_ci_deploiement::{app, body_json};
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn echo_handles_array_and_nested_objects() {
    let payload = json!([{"a": [1, 2, null]}, "texte", false]);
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
async fn echo_rejects_invalid_json() {
    let req = Request::builder()
        .method("POST")
        .uri("/echo")
        .header("content-type", "application/json")
        .body(Body::from("{invalide"))
        .unwrap();
    let resp = app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unknown_route_is_404_and_health_has_json_content_type() {
    let req = Request::builder()
        .method("GET")
        .uri("/inconnu")
        .body(Body::empty())
        .unwrap();
    assert_eq!(app().oneshot(req).await.unwrap().status(), StatusCode::NOT_FOUND);

    let req = Request::builder()
        .method("GET")
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    let resp = app().oneshot(req).await.unwrap();
    assert_eq!(resp.headers()["content-type"], "application/json");
}
