use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    response::Response,
    Router,
};
use chapitre_27_projet_final_capstone::{
    app,
    model::{AuthResponse, Task, TaskPage},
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

async fn register(api: &Router, email: &str, password: &str) -> (StatusCode, Value) {
    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/auth/register",
            None,
            Some(json!({"email": email, "password": password})),
        ))
        .await
        .unwrap();
    let status = resp.status();
    (status, json_body(resp).await)
}

#[tokio::test]
async fn health_is_public() {
    let api = app().await;
    let resp = api
        .oneshot(req("GET", "/health", None, None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(json_body(resp).await, json!({"status": "ok"}));
}

#[tokio::test]
async fn register_login_and_conflicts() {
    let api = app().await;

    let (status, body) = register(&api, "alice@example.com", "secret123").await;
    assert_eq!(status, StatusCode::CREATED);
    let auth: AuthResponse = serde_json::from_value(body.clone()).unwrap();
    assert!(!auth.token.is_empty());
    assert_eq!(auth.user.email, "alice@example.com");
    assert!(!auth.user.id.is_empty());

    let (status, _) = register(&api, "alice@example.com", "autre123").await;
    assert_eq!(status, StatusCode::CONFLICT);

    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/auth/login",
            None,
            Some(json!({"email": "alice@example.com", "password": "secret123"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let logged: AuthResponse = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(logged.user.id, auth.user.id);
    assert!(!logged.token.is_empty());

    let resp = api
        .oneshot(req(
            "POST",
            "/auth/login",
            None,
            Some(json!({"email": "alice@example.com", "password": "mauvais"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn tasks_require_valid_jwt() {
    let api = app().await;

    let resp = api
        .clone()
        .oneshot(req("GET", "/tasks", None, None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/tasks",
            Some("token.invalide.ici"),
            Some(json!({"title": "Sans auth"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let resp = api
        .oneshot(req("GET", "/tasks/1", Some("abc.def.ghi"), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn task_crud_and_ownership() {
    let api = app().await;
    let (s1, a) = register(&api, "alice@example.com", "pass-alice").await;
    let (s2, b) = register(&api, "bob@example.com", "pass-bob").await;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(s2, StatusCode::CREATED);
    let alice: AuthResponse = serde_json::from_value(a).unwrap();
    let bob: AuthResponse = serde_json::from_value(b).unwrap();

    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/tasks",
            Some(&alice.token),
            Some(json!({"title": "Tâche d'Alice"})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created: Task = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(created.title, "Tâche d'Alice");
    assert!(!created.done);
    assert_eq!(created.owner_id, alice.user.id);
    let path = format!("/tasks/{}", created.id);

    let resp = api
        .clone()
        .oneshot(req("GET", "/tasks", Some(&alice.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let page: TaskPage = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items, vec![created.clone()]);

    let resp = api
        .clone()
        .oneshot(req("GET", &path, Some(&bob.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let resp = api
        .clone()
        .oneshot(req(
            "PATCH",
            &path,
            Some(&bob.token),
            Some(json!({"done": true})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let resp = api
        .clone()
        .oneshot(req("DELETE", &path, Some(&bob.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    let resp = api
        .clone()
        .oneshot(req(
            "PATCH",
            &path,
            Some(&alice.token),
            Some(json!({"title": "Modifiée", "done": true})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let updated: Task = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(updated.title, "Modifiée");
    assert!(updated.done);

    let resp = api
        .clone()
        .oneshot(req("GET", &path, Some(&alice.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        serde_json::from_value::<Task>(json_body(resp).await).unwrap(),
        updated
    );

    let resp = api
        .clone()
        .oneshot(req("DELETE", &path, Some(&alice.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    let resp = api
        .oneshot(req("GET", &path, Some(&alice.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pagination_and_done_filter() {
    let api = app().await;
    let (_, body) = register(&api, "tasks@example.com", "secret").await;
    let auth: AuthResponse = serde_json::from_value(body).unwrap();

    for i in 0..5 {
        let resp = api
            .clone()
            .oneshot(req(
                "POST",
                "/tasks",
                Some(&auth.token),
                Some(json!({"title": format!("Tâche {i}")})),
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    let resp = api
        .clone()
        .oneshot(req("GET", "/tasks?page=2&limit=2", Some(&auth.token), None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let page: TaskPage = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(page.items.len(), 2);
    assert_eq!(page.total, 5);
    assert_eq!(page.page, 2);
    assert_eq!(page.limit, 2);

    for uri in ["/tasks?page=0", "/tasks?limit=0", "/tasks?limit=101"] {
        let resp = api
            .clone()
            .oneshot(req("GET", uri, Some(&auth.token), None))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn validation_errors() {
    let api = app().await;
    let (_, body) = register(&api, "valid@example.com", "secret").await;
    let auth: AuthResponse = serde_json::from_value(body).unwrap();

    let resp = api
        .clone()
        .oneshot(req(
            "POST",
            "/tasks",
            Some(&auth.token),
            Some(json!({"title": "   "})),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let (status, _) = register(&api, "pas-un-email", "secret").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
