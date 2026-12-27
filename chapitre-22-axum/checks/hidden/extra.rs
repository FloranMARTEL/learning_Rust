use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    response::Response,
};
use chapitre_22_axum::{app, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

fn req(method: &str, uri: &str, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    builder
        .body(body.map(|v| Body::from(v.to_string())).unwrap_or_else(Body::empty))
        .unwrap()
}

async fn body_json(resp: Response) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn ids_are_not_reused_after_delete() {
    let state = AppState::default();
    let _ = app(state.clone())
        .oneshot(req("POST", "/todos", Some(json!({"title": "a"}))))
        .await
        .unwrap();
    let _ = app(state.clone())
        .oneshot(req("DELETE", "/todos/1", None))
        .await
        .unwrap();
    let resp = app(state)
        .oneshot(req("POST", "/todos", Some(json!({"title": "b"}))))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    assert_eq!(body_json(resp).await["id"], 2);
}

#[tokio::test]
async fn empty_list_initially() {
    let resp = app(AppState::default())
        .oneshot(req("GET", "/todos", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(body_json(resp).await, json!([]));
}

#[tokio::test]
async fn unknown_route_is_404() {
    let resp = app(AppState::default())
        .oneshot(req("GET", "/inconnu", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn invalid_json_body_is_400() {
    let request = Request::builder()
        .method("POST")
        .uri("/todos")
        .header("content-type", "application/json")
        .body(Body::from("{"))
        .unwrap();
    let resp = app(AppState::default()).oneshot(request).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn non_numeric_id_is_rejected() {
    let resp = app(AppState::default())
        .oneshot(req("GET", "/todos/abc", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
