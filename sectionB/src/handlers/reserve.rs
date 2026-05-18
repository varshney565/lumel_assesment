use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use uuid::Uuid;

use crate::{model::{InitBody, ReserveBody}, store::{Reservation, ShareStore}};

pub async fn reserve (
    State(store): State<ShareStore>,
    Json(body): Json<ReserveBody>,
)  -> impl IntoResponse {
    // if body.user_id.is_empty() {
    //     // (
    //     //     StatusCode::BAD_REQUEST,
    //     //     Json(serde_json::json!({"error" : "user_id is required"})),
    //     // )
    //     ()
    // } 
    let mut s = store.lock().unwrap();
    let now = SystemTime::now();

    let expired :  Vec<String> = s.reservations
    .iter()
    .filter(|(_,r)| now > r.expires_at)
    .map(|(id,_)| id.clone())
    .collect();

    for id in expired {
        s.reservations.remove(&id);
        s.inventory += 1;
    }

    if s.inventory > 0 {
        s.inventory -= 1;
        let res_id = Uuid::new_v4().to_string();
        let expires_at = now + Duration::from_secs(300);
        s.reservations.insert(res_id.clone(), 
            Reservation {
                user_id : body.user_id,
                expires_at
            },
        );
        let expires_secs = expires_at.duration_since(UNIX_EPOCH).unwrap().as_secs();

        (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "reservation_id" : res_id,
                "expires_at":expires_secs
            })),
        )
    }else {
        s.waitlist.push(body.user_id);
        let position = s.waitlist.len();
        (
            StatusCode::ACCEPTED,
            Json(serde_json::json!({
                "message" : "Added to waitlist",
                "waitlist_position":position
            })),
        )
    }
}