use axum::{Router, routing::get};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;
use tracing_subscriber;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use crate::{auth::AuthBackend, db::connect_db};
use tower_http::cors::{CorsLayer, Any};

mod db;
mod models;
mod routes;
mod auth;

#[derive(Clone)]
struct AppState {
    db_pool: PgPool,
    auth_backend: AuthBackend,
}


#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), sqlx::Error>{
    let cors = CorsLayer::new()
        .allow_origin("http://localhost:5173".parse::<axum::http::HeaderValue>().unwrap())
        .allow_methods(vec![
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers(vec![
            axum::http::HeaderName::from_static("content-type"),
            axum::http::HeaderName::from_static("accept"),
            axum::http::HeaderName::from_static("authorization"),
        ])
        .allow_credentials(true);
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    
    // Run migrations
    dotenv::dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");
    
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let auth_backend = AuthBackend::new(pool.clone(), jwt_secret);
    let state = AppState {
        db_pool: pool.clone(),
        auth_backend: auth_backend.clone(),
    };
    let app = Router::new()
        .route(
            "/",
            get(|| async { "Welcome to the Kaftan Store API!  🚀" }),
        )
        .merge(routes::create_routes(state.clone(), auth_backend))
        .with_state(state)
        .layer(cors);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8000));
    println!("Backend running at http://{}", addr);

    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
    Ok(())
}
