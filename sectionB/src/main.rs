use std::sync::{Arc,Mutex};
use axum::{
    routing::{get,post},
    Router,
};
mod store;
mod model;
mod handlers;
#[tokio::main]
async fn main() {
    let store = Arc::new(Mutex::new(store::Store::default()));

    let app = Router::new().route("/initialize", post(handlers::initialize::initialize))
            .route("/reserve",post(handlers::reserve::reserve))
            .route("/status",get(handlers::status::status))
            .with_state(store);

    let addr = "0.0.0.0:8080";
    println!("Server running on {}",addr);


    // axum::Server::bind(&addr.parse().unwrap()).serve(app.into_service()).await.unwrap();

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}   
