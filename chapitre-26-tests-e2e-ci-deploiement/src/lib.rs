#![allow(dead_code, unused_variables, unused_imports)]

use axum::{
    routing::{get, post},
    Json, Router,
};
use serde_json::Value;

/// Construit une petite application testable sans serveur externe :
/// - `GET /health` -> 200 `{"status":"ok"}`
/// - `POST /echo` -> 200 avec le JSON reçu (tel quel)
/// - `GET /version` -> 200 `{"version": env!("CARGO_PKG_VERSION")}`
pub fn app() -> Router {
    todo!()
}

async fn health() -> Json<Value> {
    todo!()
}

async fn echo(payload: Json<Value>) -> Json<Value> {
    todo!()
}

async fn version() -> Json<Value> {
    todo!()
}

/// Helper de test : lit le corps d'une `Response` et le parse en JSON.
pub async fn body_json(resp: axum::response::Response) -> Value {
    todo!()
}
