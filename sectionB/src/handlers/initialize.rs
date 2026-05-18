use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use crate::{model::InitBody, store::ShareStore};

pub async fn initialize(
    State(store): State<ShareStore>,
    Json(body): Json<InitBody>,
) -> impl IntoResponse {
    // if body.count < 0 {
    //     return (
    //         StatusCode::BAD_REQUEST,
    //         Json(serde_json::json!({"error":"count must be >= 0"})),
    //     );
    // }
    

    
    let mut s = store.lock().unwrap();
    s.inventory = body.count;
    s.reservations.clear();
    s.waitlist.clear();
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "message" : "inventory initialized",
            "inventory" : body.count
        }))
    )
}