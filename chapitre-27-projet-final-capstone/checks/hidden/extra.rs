use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    response::Response,
    Router,
};
use chapitre_27_projet_final_capstone::{
    app,
    model::{AuthResponse, TaskPage},
};
use serde_json::{json, Value};
use tower::ServiceExt;

fn req(method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header("authorization", format!("Bearer {t}"));
    }
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    builder
        .body(
            body.map(|v| Body::from(v.to_string()))
                .unwrap_or_else(Body::empty),
        )
        .unwrap()
}

async fn json_body(resp: Response) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

async fn register(api: &Router, email: &str) -> AuthResponse {
    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/auth/register",
            None,
            Some(json!({"email": email, "password": "password123"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    serde_json::from_value(json_body(resp).await).unwrap()
}

#[tokio::test]
async fn users_have_isolated_task_lists() {
    let api = app().await;
    let a = register(&api, "a@example.com").await;
    let b = register(&api, "b@example.com").await;

    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/tasks",
            Some(&a.token),
            Some(json!({"title": "A only"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = api
        .oneshot(req("GET", "/tasks", Some(&b.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let page: TaskPage = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty());
}

#[tokio::test]
async fn page_beyond_end_returns_empty_items() {
    let api = app().await;
    let a = register(&api, "page@example.com").await;
    let _ = api
        .clone()
        .oneshot(req(
            "POST",
            "/tasks",
            Some(&a.token),
            Some(json!({"title": "Une seule"})),
        ))
        .await
        .unwrap();

    let resp = api
        .oneshot(req("GET", "/tasks?page=9&limit=2", Some(&a.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let page: TaskPage = serde_json::from_value(json_body(resp).await).unwrap();
    assert!(page.items.is_empty());
    assert_eq!(page.total, 1);
    assert_eq!(page.page, 9);
}

#[tokio::test]
async fn error_responses_have_error_field() {
    let api = app().await;
    let resp = api
        .clone()
        .oneshot(req("GET", "/tasks", None, None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let body = json_body(resp).await;
    assert!(body["error"].as_str().is_some());

    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/auth/register",
            None,
            Some(json!({"email": "x", "password": ""})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn malformed_json_is_rejected() {
    let api = app().await;
    let request = Request::builder()
        .method("POST")
        .uri("/auth/login")
        .header("content-type", "application/json")
        .body(Body::from("{"))
        .unwrap();
    let resp = api.oneshot(request).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
