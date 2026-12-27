use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    response::Response,
};
use chapitre_22_axum::{app, AppState, Todo};
use serde_json::{json, Value};
use tower::ServiceExt;

fn request(method: &str, uri: &str, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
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

async fn text_body(resp: Response) -> String {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn health_returns_ok() {
    let resp = app(AppState::default())
        .oneshot(request("GET", "/health", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(text_body(resp).await, "ok");
}

#[tokio::test]
async fn create_then_list_todos() {
    let state = AppState::default();
    let resp = app(state.clone())
        .oneshot(request(
            "POST",
            "/todos",
            Some(json!({"title": "Apprendre Axum"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created: Todo = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(created.id, 1);
    assert_eq!(created.title, "Apprendre Axum");
    assert!(!created.done);

    let resp = app(state.clone())
        .oneshot(request(
            "POST",
            "/todos",
            Some(json!({"title": "Écrire des tests"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let second: Todo = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(second.id, 2);

    let resp = app(state)
        .oneshot(request("GET", "/todos", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let items: Vec<Todo> = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(items, vec![created, second]);
}

#[tokio::test]
async fn create_todo_rejects_empty_title() {
    let resp = app(AppState::default())
        .oneshot(request("POST", "/todos", Some(json!({"title": "   "}))))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn get_todo_by_id_found_and_missing() {
    let state = AppState::default();
    let resp = app(state.clone())
        .oneshot(request(
            "POST",
            "/todos",
            Some(json!({"title": "Une tâche"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = app(state.clone())
        .oneshot(request("GET", "/todos/1", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(json_body(resp).await["title"], "Une tâche");

    let resp = app(state)
        .oneshot(request("GET", "/todos/999", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_todo_returns_204_then_404() {
    let state = AppState::default();
    let _ = app(state.clone())
        .oneshot(request(
            "POST",
            "/todos",
            Some(json!({"title": "À supprimer"})),
        ))
        .await
        .unwrap();

    let resp = app(state.clone())
        .oneshot(request("DELETE", "/todos/1", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    let resp = app(state)
        .oneshot(request("DELETE", "/todos/1", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
