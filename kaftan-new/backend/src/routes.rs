use std::{fs, usize};

use crate::{auth::{AuthBackend, Credentials, User}, models::{AddToCart, CartItem, NewProduct, Order, Product, Registration}, AppState};
use axum::{
    body::Bytes, extract::{Path, Query, Request, State}, http::StatusCode, middleware::{from_fn, Next}, response::IntoResponse, routing::{delete, get, post}, Json, Router
};
use axum_extra::extract::Multipart;
use axum_login::{AuthSession, login_required};
use bcrypt::hash;

use reqwest::header;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tower_sessions::{SessionManagerLayer, MemoryStore};
use tracing::{debug, error, field, info, warn};
use uuid::Uuid;
use validator::Validate;
// Error response structure
#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Deserialize)]
pub struct PaginationParams {
    limit: Option<i64>,
    offset: Option<i64>,
}


// Constants for SQL
const GET_PRODUCTS_QUERY: &str = "SELECT id, name, description, price, image_url, size, color, in_stock, created_at FROM products LIMIT $1 OFFSET $2"; // Add pagination later
const GET_PRODUCT_BY_ID_QUERY: &str = "SELECT * FROM products WHERE id = $1";
const ADD_PRODUCT_QUERY: &str = r#"
    INSERT INTO products (id, name, description, price, image_url, size, color, in_stock, created_at)
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
    RETURNING id, name, description, price, image_url, size, color, in_stock, created_at
"#;
const DELETE_PRODUCT:&str = r#"DELETE FROM products WHERE id = $1"#;
const GET_CART_QUERY: &str = r#"
    SELECT ci.* FROM cart_items ci
    JOIN carts c ON ci.cart_id = c.id
    WHERE c.user_id = $1
"#;
const CREATE_OR_GET_CART_QUERY: &str = r#"
    INSERT INTO carts (user_id)
    VALUES ($1)
    ON CONFLICT (user_id) DO UPDATE SET user_id = EXCLUDED.user_id
    RETURNING id
"#;
const GET_CART_ID_QUERY: &str = "SELECT id FROM carts WHERE user_id = $1";
const ADD_CART_ITEM_QUERY: &str = r#"
    INSERT INTO cart_items (cart_id, product_id, quantity)
    VALUES ($1, $2, $3)
    ON CONFLICT (cart_id, product_id) DO UPDATE
    SET quantity = cart_items.quantity + EXCLUDED.quantity
    RETURNING *
"#;
const REMOVE_CART_ITEM_QUERY: &str = "DELETE FROM cart_items WHERE id = $1";
const CHECKOUT_ITEMS_QUERY: &str = r#"
    SELECT ci.product_id, ci.quantity, p.price, p.in_stock
    FROM cart_items ci
    JOIN carts c ON ci.cart_id = c.id
    JOIN products p ON ci.product_id = p.id
    WHERE c.user_id = $1 FOR UPDATE  -- Lock for concurrency
"#;
const CREATE_ORDER_QUERY: &str = r#"
    INSERT INTO orders (user_id, total_amount, status)
    VALUES ($1, $2, 'pending')
    RETURNING id, user_id, total_amount, status, created_at, updated_at
"#;
const ADD_ORDER_ITEM_QUERY: &str = r#"
    INSERT INTO order_items (order_id, product_id, quantity, price)
    VALUES ($1, $2, $3, $4)
"#;
const DEDUCT_STOCK_QUERY: &str = "UPDATE products SET in_stock = in_stock - $1 WHERE id = $2";
const CLEAR_CART_QUERY: &str =
    "DELETE FROM cart_items WHERE cart_id IN (SELECT id FROM carts WHERE user_id = $1)";


pub fn create_routes(pool: AppState, auth_backend: AuthBackend) -> Router<AppState> {
    
    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store.clone())
        .with_secure(false);

    Router::new()
        // Products
        .route("/products", get(get_products).post(add_product))
        .route("/products/{id}", get(get_product_by_id))
        .route("/products/add", post(add_product))
        // Cart
        .route("/cart/{user_id}", get(get_cart))
        .route("/cart/add", post(add_to_cart).route_layer(login_required!(AuthBackend, login_url = "/login")))
        .route("/cart/remove/{id}", delete(remove_cart_item))
        // Checkout
        .route("/checkout/{user_id}", post(checkout).route_layer(login_required!(AuthBackend, login_url = "/login")))
        .route("/register", post(register_user))
        .route("/login", post(login))
        .route("/logout", post(logout).route_layer(login_required!(AuthBackend, login_url = "/login")))
        .route("/health", get(health_check))
        .route("/verify-token", post(verify_token).with_state(auth_backend.clone()))
        .route("/verify-session", get(verify_session))
        .route("/admin/products/add", post(add_product).route_layer(from_fn(admin_guard)))
        .route("/admin/products", get(list_products))
        .route("/admin/products/{id}", delete(delete_product))
        .route("/admin/check-admins", get(check_admins))
        .layer(axum_login::AuthManagerLayerBuilder::new(auth_backend, session_layer).build())
}

fn internal_error<E: std::fmt::Debug>(err: E) -> (StatusCode, Json<ErrorResponse>) {
    error!("Error: {:?}", err);
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse { error: format!("Failed to process request: {:?}", err), }),
    )
}

async fn admin_guard(auth_session: AuthSession<AuthBackend>, req: Request, next: Next) -> impl IntoResponse {
    if let Some(user) = &auth_session.user {
        if user.is_admin() {
            return next.run(req).await;
        } else {
            (StatusCode::FORBIDDEN, Json(ErrorResponse { error: "Admin access required".to_string() })).into_response()
        }
    } else {
        (StatusCode::UNAUTHORIZED, Json(ErrorResponse { error: "Authentication required".to_string() })).into_response()
    }
}

pub async fn list_products(
    Query(params): Query<PaginationParams>,
    State(state): State<AppState>
) -> impl IntoResponse {
    let _limit = params.limit.unwrap_or(100);
    let _offset = params.offset.unwrap_or(0);
    match sqlx::query_as::<_, Product>(GET_PRODUCTS_QUERY)
        .bind(_limit)
        .bind(_offset)
        .fetch_all(&state.db_pool)
        .await
    {
        Ok(products) => (StatusCode::OK, Json(products)).into_response(),
        Err(e) => internal_error(e).into_response(),
    }
}

pub async fn check_admins(State(state): State<AppState>) -> impl IntoResponse {
    let admin_count: i64 = match sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
        .fetch_one(&state.db_pool)
        .await {
            Ok(count) => count,
            Err(e) => {
                error!("Failed to check admin count: {:?}", e);
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse {
                        error: "Failed to check admin status".to_string(),
                    }),
                ).into_response();
            }
        };
        (
            StatusCode::OK,
            Json(serde_json::json!({"can_register_admin": admin_count == 0})),
        ).into_response()
}

pub fn save_image(file_name: String, data: Bytes) -> Result<String, std::io::Error> {
    let upload_dir = "./uploads";
    std::fs::create_dir_all(upload_dir)?;
    let file_path = format!("{}/{}", upload_dir, file_name);
    std::fs::write(&file_path, &data)?;
    Ok(file_path)
}

pub async fn delete_product(State(state): State<AppState>,Path(id): Path<i32>) -> impl IntoResponse {
    match sqlx::query(DELETE_PRODUCT)
        .bind(id)
        .execute(&state.db_pool)
        .await
    {
        Ok(result) if result.rows_affected() > 0 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Product with id {} not found", id),
            }),
        ).into_response(),
        Err(e) => internal_error(e).into_response(),
    }
}

// health check
async fn health_check(State(app_state): State<AppState>) -> StatusCode {
    match sqlx::query("SELECT 1").fetch_one(&app_state.db_pool).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

// Register user

pub async fn register_user(
    State(pool): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    Json(registration): Json<Registration>,
) -> impl IntoResponse {
    debug!("Register attempt for email: {}", registration.email);
    if let Err(errors) = registration.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .map(|(field, errs)| {
                let msgs: Vec<String> = errs
                    .iter()
                    .filter_map(|e| e.message.clone().map(|m|m.to_string()))
                    .collect();
                format!("{}: {}", field, msgs.join(", "))
            })
            . collect();
        warn!("Validation errors for registration: {}", error_messages.join("; "));
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: format!("Validation errors: {}", error_messages.join("; ")),
            }),
        ).into_response();
    }
    let user_role = registration.role.unwrap_or("user".to_string());
    // Check if any admins exist

    let admin_count: i64 = match sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
        .fetch_one(&pool.db_pool)
        .await {
            Ok(count) => count,
            Err(e) => {
                error!("Failed to check admin count: {:?}", e);
                return internal_error(e).into_response();
            }
        };

    // Allow admin registration only if no admins exist
    if user_role == "admin" && admin_count > 0 && (auth_session.user.is_none() || !auth_session.user.unwrap().is_admin()) {
        return (
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "Only admins can register admin accounts".to_string(),
            }),
        ).into_response();
    }

    const PRODUCTION_COST: u32 = 12;
    let hashed_password = match hash(&registration.password, PRODUCTION_COST){
        Ok(hash) => hash,
        Err(e) => {
            error!("Password hashing failed: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "Failed to process registration".to_string(),
                }),
            ).into_response();
        }
    };

    let mut tx = match pool.db_pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            error!("Failed to start transaction: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "Failed to process registration".to_string(),
                }),
            ).into_response();
        }
    };
    let user_id = uuid::Uuid::new_v4();
    match sqlx::query(
        r#"INSERT INTO users (id, email, password_hash, role) VALUES ($1, $2, $3, $4) RETURNING id"#,)
        .bind(user_id)
        .bind(&registration.email)
        .bind(hashed_password)
        .bind(&user_role)
        .execute(&mut *tx)
        .await
        {
            Ok(_) => (),
            Err(e) => {
                error!("Failed to insert user: {}", e);
                let _ = tx.rollback().await;
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        error: "Failed to register user".to_string(),
                    }),
                ).into_response();
            }
        };
    
    if let Err(e) = tx.commit().await {
        error!("Failed to commit transaction: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to register user".to_string(),
            }),
        ).into_response();
    }

    debug!("User registered: {} with role: {}", registration.email, user_role);
    (
        StatusCode::CREATED,
        Json(serde_json::json!({"user_id": user_id.to_string(), "role": user_role})),
    ).into_response()
}

/// Logs in a user and returns a JWT token
pub async fn login(
    mut auth_session: AuthSession<AuthBackend>,
    Json(creds): Json<Credentials>,
) -> impl IntoResponse {
    debug!("Login attepmt for email: {}", creds.email);
    if let Err(errors) = creds.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .map(|(field, errs)| {
                let msgs: Vec<String> = errs
                    .iter()
                    .filter_map(|e| e.message.clone().map(|m| m.to_string()))
                    .collect();
                format!("{}:{}", field, msgs.join(", "))
            })
            .collect();
        warn!("Validation errors for login: {}", error_messages.join(";"));
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: format!("Validation errors: {}", error_messages.join("; ")),
            }),
        ).into_response();
    }

    let user = match auth_session.authenticate(creds).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "Invalid email or password".to_string(),
                }),
            ).into_response();
        }
        Err(e) => {
            error!("Authentication error: {:?}", e);
            return internal_error(e).into_response();
        }
    };

    if let Err(e) = auth_session.login(&user).await {
        error!("Failed to log in user: {:?}", e);
        return internal_error(e).into_response();
    }
    let token = match auth_session.backend.generate_jwt(&user) {
        Ok(token)=> token,
        Err(e) => {
            error!("Failed to generate JWT: {:?}",e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Failed to generate JWT: {:?}", e),
                }),
            ).into_response();
        }
    };
    debug!("Login successful for user_id: {}", user.id);
    (
        StatusCode::OK,
        [
            (header::SET_COOKIE, format!("auth_token={}; HttpOnly; SameSite=Strict", token)),
        ],
        Json(serde_json::json!({"token": token, "user_id": user.id.to_string(), "role": user.role})),
    ).into_response()
}

pub async fn logout(
    mut auth_session: AuthSession<AuthBackend>,
) -> impl IntoResponse {
    debug!("Logout attempt");
    if let Err(e) = auth_session.logout().await {
        error!("Failed to log out user: {:?}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to log out".to_string(),
            }),
        ).into_response();
    }
    debug!("Logout successful");
    (
        StatusCode::OK,
        [(header::SET_COOKIE, "auth_token=; HttpOnly; Secure; SameSite=Strict; Max-Age=0".to_string())],
        Json(serde_json::json!({"message": "Logged out successfully"})),
    ).into_response()
}
// ---- CART HANDLERS ----

pub async fn get_cart(
    State(pool): State<AppState>,
    Path(user_id): Path<String>,
   
) -> impl IntoResponse {
    // Validate user_id (e.g., UUID format)
    if user_id.trim().is_empty() {
        let error_response = ErrorResponse {
            error: "Invalid user ID".to_string(),
        };
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

    match sqlx::query_as::<_, CartItem>(GET_CART_QUERY)
        .bind(&user_id)
        .fetch_all(&pool.db_pool)
        .await
    {
        Ok(items) => (StatusCode::OK, Json(items)).into_response(),
        Err(e) => {
            error!("Failed to fetch cart for user {}: {}", user_id, e);
            let error_response = ErrorResponse {
                error: "Failed to fetch cart".to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response()
        }
    }
}

pub async fn add_to_cart(
    State(pool): State<AppState>,
    Json(payload): Json<AddToCart>,
) -> impl IntoResponse {
    // Validate input
    if let Err(errors) = payload.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .map(|(field, errs)| {
                let msgs: Vec<String> = errs
                    .iter()
                    .filter_map(|e| e.message.clone().map(|m| m.to_string()))
                    .collect();
                format!("{}: {}", field, msgs.join(", "))
            })
            .collect();
        let error_response = ErrorResponse {
            error: format!("Validation errors: {}", error_messages.join("; ")),
        };
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

    // Create or get cart
    let user_id_uuid = match Uuid::parse_str(&payload.user_id) {
        Ok(id) => id,
        Err(_) => {
            let error_response = ErrorResponse {
                error: "Invalid user ID format".to_string(),
            };
            return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
        }
    };
    let cart_id = match sqlx::query_scalar::<_, i32>(CREATE_OR_GET_CART_QUERY)
        .bind(user_id_uuid)
        .fetch_optional(&pool.db_pool)
        .await
    {
        Ok(Some(id)) => id,
        Ok(None) => match sqlx::query_scalar::<_, i32>(GET_CART_ID_QUERY)
            .bind(user_id_uuid)
            .fetch_one(&pool.db_pool)
            .await
        {
            Ok(id) => id,
            Err(e) => {
                error!("Failed to get cart ID for user {}: {}", payload.user_id, e);
                let error_response = ErrorResponse {
                    error: "Failed to get cart".to_string(),
                };
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
            }
        },
        Err(e) => {
            error!(
                "Failed to create or get cart for user {}: {}",
                payload.user_id, e
            );
            let error_response = ErrorResponse {
                error: "Failed to create or get cart".to_string(),
            };
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    };

    // Check product existence and stock
    let available_stock: Option<Decimal> =
        match sqlx::query_as::<_, (Decimal,)>("SELECT in_stock FROM products WHERE id = $1")
            .bind(payload.product_id)
            .fetch_optional(&pool.db_pool)
            .await
        {
            Ok(Some((stock,))) => Some(stock),
            Ok(None) => {
                let error_response = ErrorResponse {
                    error: "Product not found".to_string(),
                };
                return (StatusCode::NOT_FOUND, Json(error_response)).into_response();
            }
            Err(e) => {
                error!(
                    "Failed to check product stock for product {}: {}",
                    payload.product_id, e
                );
                let error_response = ErrorResponse {
                    error: "Failed to check product stock".to_string(),
                };
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
            }
        };
    if available_stock.unwrap_or(Decimal::ZERO) < Decimal::from(payload.quantity) {
        let error_response = ErrorResponse {
            error: "Insufficient stock".to_string(),
        };
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

    match sqlx::query_as::<_, CartItem>(ADD_CART_ITEM_QUERY)
        .bind(cart_id)
        .bind(payload.product_id)
        .bind(payload.quantity)
        .fetch_one(&pool.db_pool)
        .await
    {
        Ok(item) => (StatusCode::OK, Json(item)).into_response(),
        Err(e) => {
            error!(
                "Failed to add item to cart for user {}: {}",
                payload.user_id, e
            );
            let error_response = ErrorResponse {
                error: "Failed to add item to cart".to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response()
        }
    }
}

// Verify JWT token
#[derive(Deserialize, Debug)]
pub struct VerifyTokenPayload {
    pub token: String,
}
async fn verify_session(auth_session: AuthSession<AuthBackend>) -> impl IntoResponse {
    match auth_session.user {
        Some(user) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "user_id": user.id.to_string(),
                "role": user.role // Add role to response
            })),
        ).into_response(),
        None => (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "Not authenticated".to_string(),
            }),
        ).into_response(),
    }
}

pub async fn verify_token(
    State(auth_backend): State<AuthBackend>,
    Json(payload): Json<VerifyTokenPayload>,
) -> impl IntoResponse {
    match auth_backend.validate_jwt(&payload.token) {
        Ok(claims) => {
            debug!("Token verified for user_id: {}", claims.sub);
            (
                StatusCode::OK,
                Json(serde_json::json!({"user_id": claims.sub})),
            ).into_response()
        }
        Err(e) => {
            error!("Token verification failed: {:?}", e);
            (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "Invalid or expired token".to_string(),
                }),
            ).into_response()
        }
    }
}

pub async fn remove_cart_item(
    State(pool): State<AppState>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    match sqlx::query(REMOVE_CART_ITEM_QUERY)
        .bind(id)
        .execute(&pool.db_pool)
        .await
    {
        Ok(rows) => {
            if rows.rows_affected() == 0 {
                let error_response = ErrorResponse {
                    error: "Cart item not found".to_string(),
                };
                (StatusCode::NOT_FOUND, Json(error_response)).into_response()
            } else {
                (StatusCode::NO_CONTENT, Json(())).into_response()
            }
        }
        Err(e) => {
            error!("Failed to remove cart item {}: {}", id, e);
            let error_response = ErrorResponse {
                error: "Failed to remove cart item".to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response()
        }
    }
}

// -- CHECKOUT ---

pub async fn checkout(
    State(pool): State<AppState>,
    Path(user_id): Path<String>,
    auth_session: AuthSession<AuthBackend>,
) -> impl IntoResponse {
    let auth_user: Option<User> = auth_session.user;
    if auth_user.is_none() || auth_user.unwrap().id.to_string() != user_id
    {
        warn!("Unauthorized checkot attempt for user_id: {}", user_id);
        return (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse{
                error: "Unauthorized access".to_string(),
            }),
        ).into_response();
    }

    //Validate user_id as UUID
   if let Err(err) = crate::models::validate_user_id(&user_id) {
    warn!("Invalid user_id format: {}", user_id);
    return (
        StatusCode::BAD_REQUEST,
        Json(ErrorResponse {
            error: format!("Invalid user ID: {}", err),
        }),
    ).into_response();
   }
   let user_id_uuid = Uuid::parse_str(&user_id).unwrap();

   // Start Transaction
    let mut tx = match pool.db_pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            error!("Failed to start transaction for user {}: {}", user_id, e);
            let error_response = ErrorResponse {
                error: "Failed to start checkout".to_string(),
            };
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    };

    // Get locked cart items with stock check
    let items: Vec<(i32, i32, Decimal, Decimal)> = match sqlx::query_as(CHECKOUT_ITEMS_QUERY)
        .bind(&user_id_uuid)
        .fetch_all(&mut *tx)
        .await
    {
        Ok(items) => items,
        Err(e) => {
            error!(
                "Failed to fetch cart items for checkout for user {}: {}",
                user_id, e
            );
            let error_response = ErrorResponse {
                error: "Failed to fetch cart items".to_string(),
            };
            let _ = tx.rollback().await;
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    };

    if items.is_empty() {
        let _ = tx.rollback().await;
        let error_response = ErrorResponse {
            error: "Cart is empty".to_string(),
        };
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

    // Validate stock and calculate total with Decimal
    let mut total = Decimal::ZERO;
    for (product_id, qty, price, stock) in &items {
        if *stock < (*qty).into() {
            warn!(
                "Insufficient stock for product {} ({} needed, {} available)",
                product_id, qty, stock
            );
            let _ = tx.rollback().await;
            let error_response = ErrorResponse {
                error: "Insufficient stock".to_string(),
            };
            return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
        }
        total += *price * Decimal::from(*qty as i64);
        // Deduct Stock
        if let Err(e) = sqlx::query(DEDUCT_STOCK_QUERY)
            .bind(*qty)
            .bind(*product_id)
            .execute(&mut *tx)
            .await
        {
            error!("Failed to deduct stock product {}: {}", product_id, e);
            let error_response = ErrorResponse {
                error: "Stock update failed".to_string(),
            };
            let _ = tx.rollback().await;
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    }

    // Create Order
    let order: Order = match sqlx::query_as(CREATE_ORDER_QUERY)
        .bind(&user_id_uuid)
        .bind(total)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(order) => order,
        Err(e) => {
            error!("Failed to create order for {}: {}", user_id, e);
            let _ = tx.rollback().await;
            let error_response = ErrorResponse {
                error: "Order creation failed".to_string(),
            };
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    };

    // Add Order Items (Snapshot of prices)
    for (product_id, qty, price, _stock) in &items {
        if let Err(e) = sqlx::query(ADD_ORDER_ITEM_QUERY)
            .bind(order.id)
            .bind(*product_id)
            .bind(*qty)
            .bind(*price)
            .execute(&mut *tx)
            .await
        {
            error!("Failed to add order item for order {}: {}", order.id, e);
            let _ = tx.rollback().await;
            let error_response = ErrorResponse {
                error: "Failed to add order items".to_string(),
            };
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    }

    // Clear Cart
    if let Err(e) = sqlx::query(CLEAR_CART_QUERY)
        .bind(&user_id_uuid)
        .execute(&mut *tx)
        .await
    {
        error!("Failed to clear cart for user {}: {}", user_id, e);
        let _ = tx.rollback().await;
        let error_response = ErrorResponse {
            error: "Failed to clear cart".to_string(),
        };
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
    }
    // Commit Transaction
    if let Err(e) = tx.commit().await {
        error!("Failed to commit transaction for user {}: {}", user_id, e);
        let error_response = ErrorResponse {
            error: "Checkout failed".to_string(),
        };
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
    }
    info!("Checkout successful for user {}: order id {}", user_id, order.id);
    (StatusCode::OK, Json(order)).into_response()
}

// ---- PRODUCT HANDLERS ----
pub async fn get_products(
    Query(params): Query<PaginationParams>,
    State(pool): State<AppState>,
) -> impl IntoResponse {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);

    match sqlx::query_as::<_, Product>(GET_PRODUCTS_QUERY)
        .bind(limit)
        .bind(offset)
        .fetch_all(&pool.db_pool)
        .await
    {
        Ok(products) => (StatusCode::OK, Json(products)).into_response(),
        Err(e) => {
            error!("Failed to fetch products: {}", e);
            let error_response = ErrorResponse {
                error: "Failed to fetch products".to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response()
        }
    }
}

pub async fn get_product_by_id(
    State(pool): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> impl IntoResponse {
    match sqlx::query_as::<_, Product>(GET_PRODUCT_BY_ID_QUERY)
        .bind(id)
        .fetch_optional(&pool.db_pool)
        .await
    {
        Ok(Some(product)) => (StatusCode::OK, Json(product)).into_response(),
        Ok(None) => {
            let error_response = ErrorResponse {
                error: "Product not found".to_string(),
            };
            (StatusCode::NOT_FOUND, Json(error_response)).into_response()
        }
        Err(e) => {
            error!("Failed to fetch product by id {}: {}", id, e);
            let error_response = ErrorResponse {
                error: "Failed to fetch product, Server Error".to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response()
        }
    }
}

pub async fn add_product(
    State(pool): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    //Admin Access Only
    let auth_user: Option<User> = auth_session.user;
    if auth_user.is_none() || !auth_user.unwrap().is_admin() {
        warn!("Unauthorized add_product attempt");
        return (
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse{
                error: "Admin access required".to_string(),
            }),
        ).into_response();
    }

    let mut product = NewProduct { 
        name: String::new(), 
        description: None, 
        price: Decimal::ZERO, 
        image_url: None, 
        size: None, 
        color: None, 
        in_stock: None,
    };
    let mut image_filename = None;
    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let field_name = field.name().map(|s| s.to_string());
        match field_name.as_deref() {
            Some("name") => {
                product.name = field.text().await.unwrap_or_default();
            }
            Some("description") => {
                product.description = field.text().await.ok();
            }
            Some("price") => {
                product.price = field.text().await.unwrap_or_default().parse::<Decimal>().unwrap_or(Decimal::ZERO);
            }
            Some("size") => {
                product.size = field.text().await.ok();
            }
            Some("color") => {
                product.color = field.text().await.ok();
            }
            Some("in_stock") => {
                product.in_stock = field
                    .text()
                    .await
                    .ok()
                    .and_then(|s| s.parse::<Decimal>().ok());
            }
            Some("image") => {
                if let Some(file_name) = field.file_name().map(|s| s.to_string()) {
                    let data = field.bytes().await.unwrap_or_default();
                    let upload_dir = "./uploads";
                    fs::create_dir_all(upload_dir).unwrap_or(());
                    let file_path = format!("{}/{}", upload_dir, file_name);
                    if let Err(e) = std::fs::write(&file_path, data) {
                        error!("Failed to save uploaded image: {:?}", e);
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(ErrorResponse {
                                error: "Failed to save image".to_string(),
                            }),
                        ).into_response();
                    }
                    // Generate a URL (e.g. , served statically from /uploads)
                    image_filename = Some(&file_name);
                    product.image_url = Some(format!("/uploads/{}", file_name));
                }
            }
            _ => {}
        }
    }
    // Validate input
    if let Err(errors) = product.validate() {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .map(|(field, errs)| {
                let msgs: Vec<String> = errs
                    .into_iter()
                    .filter_map(|e| e.message.clone().map(|m| m.to_string()))
                    .collect();
                format!("{}: {}", field, msgs.join(", "))
            })
            .collect();
        let error_response = ErrorResponse {
            error: format!("Validation errors: {}", error_messages.join("; ")),
        };
        return (StatusCode::BAD_REQUEST, Json(error_response)).into_response();
    }

   
    let mut tx = match pool.db_pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            error!("Failed to start transaction: {}", e);
            let error_response = ErrorResponse {
                error: "Failed to add product".to_string(),
            };
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
        }
    };

    let product_id = uuid::Uuid::new_v4();
    match sqlx::query_as::<_, Product>(ADD_PRODUCT_QUERY)
        .bind(&product_id)
        .bind(&product.name)
        .bind(&product.description)
        .bind(product.price)
        .bind(&product.image_url)
        .bind(&product.size)
        .bind(&product.color)
        .bind(product.in_stock)
        .fetch_one(&mut *tx)
        .await
    {
       Ok(row) => {
            if let Err(e) = tx.commit().await {
                error!("Failed to commit transaction: {}", e);
                let error_response = ErrorResponse {
                    error: "Failed to add product".to_string(),
                };
                return (
                    StatusCode::INTERNAL_SERVER_ERROR, 
                    Json(error_response)).into_response();
            }
       (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "name": product.name,
            "description": product.description,
            "price": product.price,
            "image_url": product.image_url,
            "size": product.size,
            "color": product.color,
            "in_stock": product.in_stock,
            "created_at": row.created_at,
        })),
       ).into_response()
    }
    Err(e) => {
        let _ = tx.commit().await;
        error!("Failed to commit transaction: {}", e);
        let error_response = ErrorResponse {
            error: "Failed to add product".to_string(),
        };
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response)).into_response();
    }
    };
    info!("Product added: {}", product.name);
    (StatusCode::CREATED, Json(product)).into_response()

}
