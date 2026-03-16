mod api;
mod config;
mod service;
mod storage;

use axum::{routing::post, Router};
use std::net::SocketAddr;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/load_date", post(api::handlers::load_date))
        .route("/table_data", post(api::handlers::table_data));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    info!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("server failed");
}
