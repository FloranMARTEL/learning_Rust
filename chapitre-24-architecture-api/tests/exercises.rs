use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    response::IntoResponse,
};
use chapitre_24_architecture_api::{
    app,
    error::AppError,
    model::{CreateTodo, ListResponse, Todo},
    repo::TodoRepo,
    routes, service,
};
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

async fn json_body(resp: axum::response::Response) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn app_error_maps_to_status_and_json() {
    let resp = AppError::BadRequest("titre vide".into()).into_response();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(resp).await, json!({"error": "titre vide"}));

    let resp = AppError::NotFound.into_response();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert!(json_body(resp).await["error"].as_str().is_some());

    let resp = AppError::Internal("boom".into()).into_response();
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(json_body(resp).await, json!({"error": "boom"}));
}

#[test]
fn repo_insert_get_list_delete() {
    let repo = TodoRepo::default();
    let todo = Todo {
        id: "u1".into(),
        title: "A".into(),
        done: false,
    };
    assert_eq!(repo.insert(todo.clone()), todo);
    assert_eq!(repo.get("u1"), Some(todo.clone()));
    assert_eq!(repo.list(), vec![todo]);
    assert!(repo.delete("u1"));
    assert!(!repo.delete("u1"));
    assert_eq!(repo.get("u1"), None);
    assert!(repo.list().is_empty());
}

#[test]
fn service_validates_and_returns_app_result() {
    let repo = TodoRepo::default();
    assert!(matches!(
        service::create_todo(&repo, CreateTodo { title: "  ".into() }),
        Err(AppError::BadRequest(_))
    ));

    let created = service::create_todo(
        &repo,
        CreateTodo {
            title: "Faire".into(),
        },
    )
    .unwrap();
    assert_eq!(created.title, "Faire");
    assert!(!created.done);
    assert!(!created.id.is_empty());
    assert_eq!(service::get_todo(&repo, &created.id).unwrap(), created);
    assert_eq!(
        service::list_todos(&repo).unwrap(),
        ListResponse {
            items: vec![created.clone()],
            total: 1
        }
    );
    assert_eq!(service::get_todo(&repo, "inconnu"), Err(AppError::NotFound));
    assert_eq!(
        service::delete_todo(&repo, "inconnu"),
        Err(AppError::NotFound)
    );
    assert_eq!(service::delete_todo(&repo, &created.id), Ok(()));
}

#[tokio::test]
async fn routes_health_and_crud() {
    let repo = TodoRepo::default();

    let resp = routes::router(repo.clone())
        .oneshot(request("GET", "/health", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = routes::router(repo.clone())
        .oneshot(request("POST", "/todos", Some(json!({"title": "Créer"}))))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created: Todo = serde_json::from_value(json_body(resp).await).unwrap();

    let resp = routes::router(repo.clone())
        .oneshot(request("GET", "/todos", None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let list: ListResponse<Todo> = serde_json::from_value(json_body(resp).await).unwrap();
    assert_eq!(list.total, 1);
    assert_eq!(list.items, vec![created.clone()]);

    let path = format!("/todos/{}", created.id);
    let resp = routes::router(repo.clone())
        .oneshot(request("GET", &path, None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        serde_json::from_value::<Todo>(json_body(resp).await).unwrap(),
        created
    );

    let resp = routes::router(repo.clone())
        .oneshot(request("DELETE", &path, None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    let resp = routes::router(repo)
        .oneshot(request("GET", &path, None))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn routes_reject_empty_title() {
    let resp = app()
        .oneshot(request("POST", "/todos", Some(json!({"title": ""}))))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
