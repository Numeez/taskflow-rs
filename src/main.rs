use axum::{Json, Router, http::StatusCode, routing::get};
use chrono::Utc;
#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(handler_health));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let _ = axum::serve(listener, app).await;
}
#[derive(serde::Serialize)]
struct HealthResponse {
    message: String,
    timestamp: chrono::DateTime<chrono::Utc>,
}

impl HealthResponse {
    fn new(message: &str) -> Self {
        HealthResponse {
            message: message.to_string(),
            timestamp: Utc::now(),
        }
    }
}

async fn handler_health() -> (StatusCode, Json<HealthResponse>) {
    return (
        StatusCode::OK,
        Json(HealthResponse::new("Server is up and running")),
    );
}
