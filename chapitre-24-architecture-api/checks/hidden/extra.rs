use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    response::IntoResponse,
};
use chapitre_24_architecture_api::{
    app, error::AppError, model::{CreateTodo, Todo}, repo::TodoRepo, service,
};
use serde_json::Value;
use tower::ServiceExt;

#[test]
fn repo_clones_share_state() {
    let a = TodoRepo::default();
    let b = a.clone();
    let t = Todo { id: "x".into(), title: "X".into(), done: true };
    a.insert(t.clone());
    assert_eq!(b.get("x"), Some(t));
    assert!(b.delete("x"));
    assert!(a.list().is_empty());
}

#[test]
fn service_uses_unique_ids() {
    let repo = TodoRepo::default();
    let a = service::create_todo(&repo, CreateTodo { title: "A".into() }).unwrap();
    let b = service::create_todo(&repo, CreateTodo { title: "B".into() }).unwrap();
    assert_ne!(a.id, b.id);
    assert_eq!(service::list_todos(&repo).unwrap().total, 2);
}

#[tokio::test]
async fn app_error_has_single_error_field() {
    for (err, status) in [
        (AppError::BadRequest("oops".into()), StatusCode::BAD_REQUEST),
        (AppError::NotFound, StatusCode::NOT_FOUND),
        (AppError::Internal("db".into()), StatusCode::INTERNAL_SERVER_ERROR),
    ] {
        let resp = err.into_response();
        assert_eq!(resp.status(), status);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value.as_object().map(|o| o.len()), Some(1));
        assert!(value["error"].as_str().unwrap().len() > 0);
    }
}

#[tokio::test]
async fn unknown_route_and_missing_todo_are_404() {
    let req = Request::builder()
        .method("GET")
        .uri("/nope")
        .body(Body::empty())
        .unwrap();
    let resp = app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let req = Request::builder()
        .method("DELETE")
        .uri("/todos/absent")
        .body(Body::empty())
        .unwrap();
    let resp = app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn invalid_json_is_400() {
    let req = Request::builder()
        .method("POST")
        .uri("/todos")
        .header("content-type", "application/json")
        .body(Body::from("{"))
        .unwrap();
    let resp = app().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
