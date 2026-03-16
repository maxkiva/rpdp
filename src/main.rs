mod api;
mod config;
mod service;
mod state;
mod storage;

use axum::{routing::{get, post}, Router};
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::info;

use crate::config::AzureDeltaConfig;
use crate::state::AppState;
use crate::storage::delta_source::AzureDeltaSource;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let config = AzureDeltaConfig::from_env().expect("failed to load config");
    let source = AzureDeltaSource::new(config);
    let state = Arc::new(AppState::new(source));

    let app = Router::new()
        .route("/load_date", post(api::handlers::load_date))
        .route("/get_data", post(api::handlers::get_data))
        .route("/loaded_dates", get(api::handlers::show_loaded_dates))
        .route("/unload_date", post(api::handlers::unload_date))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    info!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("server failed");
}
