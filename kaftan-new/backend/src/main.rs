use std::{net::SocketAddr, path::PathBuf};

use axum::{Router, http::HeaderValue, routing::get};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, services::ServeDir};
use tower_sessions::session_store::ExpiredDeletion;
use tower_sessions_sqlx_store::PostgresStore;

use crate::auth::AuthBackend;

mod auth;
mod db;
mod models;
mod routes;
#[cfg(test)]
mod tests;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: PgPool,
    pub auth_backend: AuthBackend,
    pub upload_dir: PathBuf,
}

/// Runtime settings, read from the environment (see `.env.example`).
#[derive(Clone)]
pub struct Config {
    pub jwt_secret: String,
    pub frontend_origin: String,
    pub upload_dir: PathBuf,
    /// Mark the session cookie `Secure` (set to true when served over HTTPS).
    pub cookie_secure: bool,
}

impl Config {
    fn from_env() -> Self {
        Self {
            jwt_secret: std::env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            frontend_origin: std::env::var("FRONTEND_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
            upload_dir: std::env::var("UPLOAD_DIR")
                .unwrap_or_else(|_| "./uploads".to_string())
                .into(),
            cookie_secure: std::env::var("COOKIE_SECURE")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        }
    }
}

pub fn build_app(pool: PgPool, config: &Config) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(
            config
                .frontend_origin
                .parse::<HeaderValue>()
                .expect("FRONTEND_ORIGIN must be a valid origin"),
        )
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
            axum::http::header::AUTHORIZATION,
        ])
        .allow_credentials(true);

    let auth_backend = AuthBackend::new(pool.clone(), config.jwt_secret.clone());
    let state = AppState {
        db_pool: pool.clone(),
        auth_backend: auth_backend.clone(),
        upload_dir: config.upload_dir.clone(),
    };

    Router::new()
        .route("/", get(|| async { "Welcome to the Kaftan Store API!" }))
        .merge(routes::create_routes(pool, auth_backend, config.cookie_secure))
        .nest_service("/uploads", ServeDir::new(&config.upload_dir))
        .with_state(state)
        .layer(cors)
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env();
    let pool = db::connect_db().await;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    // Remove expired login sessions from the database once an hour.
    let session_cleanup = PostgresStore::new(pool.clone())
        .continuously_delete_expired(tokio::time::Duration::from_secs(60 * 60));
    tokio::spawn(async move {
        if let Err(e) = session_cleanup.await {
            tracing::error!("Expired session cleanup stopped: {e:?}");
        }
    });

    let app = build_app(pool, &config);

    let addr: SocketAddr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8000".to_string())
        .parse()
        .expect("BIND_ADDR must look like 127.0.0.1:8000");
    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");
    println!("Backend running at http://{}", addr);

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
