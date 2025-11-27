use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load environment variables
    dotenv::dotenv().ok();

    // Database setup
    let database_url = format!(
        "postgres://{}:{}@{}:{}/{{ project_name }}",
        std::env::var("DB_USER").unwrap_or_else(|_| "{{ db_user }}".to_string()),
        std::env::var("DB_PASSWORD").unwrap_or_else(|_| "{{ db_password }}".to_string()),
        std::env::var("DB_HOST").unwrap_or_else(|_| "{{ db_host }}".to_string()),
        std::env::var("DB_PORT").unwrap_or_else(|_| "{{ db_port }}".to_string()),
    );

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "{{ port }}".to_string())
        .parse()
        .expect("PORT must be a valid port number");

    // Build router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/payments", post(create_payment))
        .route("/api/payments/:id", get(get_payment))
        .layer(TraceLayer::new_for_http())
        .with_state(pool);

    // Run server
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Starting x402 payment API on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}

/// Health check endpoint
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "x402-payment-api".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: chrono::Utc::now(),
    })
}

/// Create a new payment
async fn create_payment(
    axum::extract::State(pool): axum::extract::State<sqlx::PgPool>,
    Json(payload): Json<CreatePaymentRequest>,
) -> impl IntoResponse {
    let id = Uuid::new_v4();
    let now = chrono::Utc::now();

    let result = sqlx::query(
        "INSERT INTO payments (id, amount, status, created_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(payload.amount)
    .bind("pending")
    .bind(now)
    .execute(&pool)
    .await;

    match result {
        Ok(_) => (
            StatusCode::CREATED,
            Json(json!({
                "id": id,
                "amount": payload.amount,
                "status": "pending",
                "created_at": now
            })),
        ),
        Err(e) => {
            tracing::error!("Database error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "Failed to create payment"
                })),
            )
        }
    }
}

/// Get a payment by ID
async fn get_payment(
    axum::extract::State(pool): axum::extract::State<sqlx::PgPool>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> impl IntoResponse {
    let result = sqlx::query_as::<_, Payment>("SELECT id, amount, status, created_at FROM payments WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await;

    match result {
        Ok(Some(payment)) => (StatusCode::OK, Json(serde_json::to_value(payment).unwrap())),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "Payment not found"})),
        ),
        Err(e) => {
            tracing::error!("Database error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
        }
    }
}

// Request/Response types
#[derive(Debug, Deserialize)]
struct CreatePaymentRequest {
    amount: i32,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct Payment {
    id: Uuid,
    amount: i32,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
    timestamp: chrono::DateTime<chrono::Utc>,
}
