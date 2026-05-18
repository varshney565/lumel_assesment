use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use crate::store::ShareStore;

pub async fn status(State(store):State<ShareStore>) -> impl IntoResponse {
    let s = store.lock().unwrap();
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "available_inventory": s.inventory,
            "waitlist_size": s.waitlist.len()
        })),
    )
}