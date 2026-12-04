use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, Request, State},
    http::{StatusCode, header},
    middleware::{Next, from_fn},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use axum_extra::extract::Multipart;
use axum_login::{AuthSession, login_required};
use bcrypt::hash;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tower_sessions::{Expiry, SessionManagerLayer, cookie::time::Duration};
use tower_sessions_sqlx_store::PostgresStore;
use tracing::{debug, error, info, warn};
use uuid::Uuid;
use validator::{Validate, ValidationErrors};

use crate::{
    AppState,
    auth::{AuthBackend, Credentials, User},
    models::{AddToCart, CartItem, CartItemView, NewProduct, Order, Product, Registration},
};

/// Largest accepted product image upload.
const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;
/// Image types accepted for product uploads (by file extension).
const ALLOWED_IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif"];

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Deserialize)]
pub struct PaginationParams {
    limit: Option<i64>,
    offset: Option<i64>,
}

// ---- SQL ----
const PRODUCT_COLUMNS: &str =
    "id, name, description, price, image_url, size, color, in_stock, created_at";
const GET_CART_QUERY: &str = r#"
    SELECT ci.id, ci.product_id, ci.quantity, p.name, p.price, p.image_url, p.in_stock
    FROM cart_items ci
    JOIN carts c ON ci.cart_id = c.id
    JOIN products p ON ci.product_id = p.id
    WHERE c.user_id = $1
    ORDER BY ci.id
"#;
const CREATE_OR_GET_CART_QUERY: &str = r#"
    INSERT INTO carts (user_id)
    VALUES ($1)
    ON CONFLICT (user_id) DO UPDATE SET user_id = EXCLUDED.user_id
    RETURNING id
"#;
const ADD_CART_ITEM_QUERY: &str = r#"
    INSERT INTO cart_items (cart_id, product_id, quantity)
    VALUES ($1, $2, $3)
    ON CONFLICT (cart_id, product_id) DO UPDATE
    SET quantity = cart_items.quantity + EXCLUDED.quantity
    RETURNING id, cart_id, product_id, quantity
"#;
/// Only deletes the item if it belongs to the given user's cart.
const REMOVE_CART_ITEM_QUERY: &str = r#"
    DELETE FROM cart_items ci
    USING carts c
    WHERE ci.cart_id = c.id AND ci.id = $1 AND c.user_id = $2
"#;
const CHECKOUT_ITEMS_QUERY: &str = r#"
    SELECT ci.product_id, ci.quantity, p.price, p.in_stock
    FROM cart_items ci
    JOIN carts c ON ci.cart_id = c.id
    JOIN products p ON ci.product_id = p.id
    WHERE c.user_id = $1
    FOR UPDATE  -- lock cart lines and products so concurrent checkouts can't oversell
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
/// How long a login lasts without any activity before the user must log in again.
const SESSION_IDLE_DAYS: i64 = 7;
/// Arbitrary constant used to serialise "is this the first admin?" checks.
const ADMIN_BOOTSTRAP_LOCK: i64 = 0x6b61_6674_616e;

pub fn create_routes(pool: PgPool, auth_backend: AuthBackend, cookie_secure: bool) -> Router<AppState> {
    // Sessions live in Postgres (table tower_sessions.session, created by the migrations), so
    // logins survive server restarts and work across several server processes.
    let session_layer = SessionManagerLayer::new(PostgresStore::new(pool))
        .with_secure(cookie_secure)
        .with_expiry(Expiry::OnInactivity(Duration::days(SESSION_IDLE_DAYS)));

    // Anyone may call these.
    let public = Router::new()
        .route("/products", get(get_products))
        .route("/products/{id}", get(get_product_by_id))
        .route("/register", post(register_user))
        .route("/login", post(login))
        .route("/health", get(health_check))
        .route("/verify-token", post(verify_token))
        .route("/verify-session", get(verify_session))
        .route("/admin/check-admins", get(check_admins));

    // Logged-in users only. Without a session these answer 401.
    let logged_in = Router::new()
        .route("/cart", get(get_cart))
        .route("/cart/add", post(add_to_cart))
        .route("/cart/remove/{id}", delete(remove_cart_item))
        .route("/checkout", post(checkout))
        .route("/logout", post(logout))
        .route_layer(login_required!(AuthBackend));

    // Admins only.
    let admin = Router::new()
        .route("/admin/products", get(list_products))
        .route(
            "/admin/products/add",
            post(add_product).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES + 64 * 1024)),
        )
        .route("/admin/products/{id}", delete(delete_product))
        .route_layer(from_fn(admin_guard));

    Router::new()
        .merge(public)
        .merge(logged_in)
        .merge(admin)
        .layer(axum_login::AuthManagerLayerBuilder::new(auth_backend, session_layer).build())
}

// ---- helpers ----

fn error_response(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(ErrorResponse { error: message.into() })).into_response()
}

/// Logs the real error, but only tells the client that something went wrong.
fn internal_error<E: std::fmt::Debug>(context: &str, err: E) -> Response {
    error!("{context}: {err:?}");
    error_response(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong, please try again")
}

fn validation_error(errors: ValidationErrors) -> Response {
    let messages: Vec<String> = errors
        .field_errors()
        .iter()
        .map(|(field, errs)| {
            let msgs: Vec<String> = errs
                .iter()
                .map(|e| e.message.as_ref().map(|m| m.to_string()).unwrap_or_else(|| e.code.to_string()))
                .collect();
            format!("{}: {}", field, msgs.join(", "))
        })
        .collect();
    error_response(StatusCode::BAD_REQUEST, format!("Validation errors: {}", messages.join("; ")))
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

fn is_foreign_key_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23503"))
}

async fn admin_guard(auth_session: AuthSession<AuthBackend>, req: Request, next: Next) -> Response {
    match &auth_session.user {
        Some(user) if user.is_admin() => next.run(req).await,
        Some(_) => error_response(StatusCode::FORBIDDEN, "Admin access required"),
        None => error_response(StatusCode::UNAUTHORIZED, "Authentication required"),
    }
}

/// The logged-in user. Only use behind `login_required!`, which guarantees one exists.
fn current_user(auth_session: &AuthSession<AuthBackend>) -> &User {
    auth_session.user.as_ref().expect("route is protected by login_required")
}

// ---- general ----

async fn health_check(State(state): State<AppState>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&state.db_pool).await {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

async fn admin_count<'e, E: sqlx::PgExecutor<'e>>(executor: E) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
        .fetch_one(executor)
        .await
}

pub async fn check_admins(State(state): State<AppState>) -> Response {
    match admin_count(&state.db_pool).await {
        Ok(count) => Json(serde_json::json!({ "can_register_admin": count == 0 })).into_response(),
        Err(e) => internal_error("Failed to check admin count", e),
    }
}

// ---- auth ----

pub async fn register_user(
    State(state): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    Json(registration): Json<Registration>,
) -> Response {
    if let Err(errors) = registration.validate() {
        return validation_error(errors);
    }
    let user_role = registration.role.clone().unwrap_or_else(|| "user".to_string());
    let caller_is_admin = auth_session.user.as_ref().is_some_and(User::is_admin);

    // bcrypt is slow: hash before opening the transaction.
    const PASSWORD_COST: u32 = 12;
    let password = registration.password.clone();
    let hashed_password = match tokio::task::spawn_blocking(move || hash(password, PASSWORD_COST)).await {
        Ok(Ok(hash)) => hash,
        Ok(Err(e)) => return internal_error("Password hashing failed", e),
        Err(e) => return internal_error("Password hashing task failed", e),
    };

    let mut tx = match state.db_pool.begin().await {
        Ok(tx) => tx,
        Err(e) => return internal_error("Failed to start transaction", e),
    };

    if user_role == "admin" && !caller_is_admin {
        // Only the very first account may make itself an admin. Take a lock so two
        // simultaneous sign-ups can't both see "no admins yet".
        if let Err(e) = sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(ADMIN_BOOTSTRAP_LOCK)
            .execute(&mut *tx)
            .await
        {
            return internal_error("Failed to take admin lock", e);
        }
        match admin_count(&mut *tx).await {
            Ok(0) => {}
            Ok(_) => {
                return error_response(StatusCode::FORBIDDEN, "Only admins can register admin accounts");
            }
            Err(e) => return internal_error("Failed to check admin count", e),
        }
    }

    let user_id = Uuid::new_v4();
    if let Err(e) = sqlx::query("INSERT INTO users (id, email, password_hash, role) VALUES ($1, $2, $3, $4)")
        .bind(user_id)
        .bind(&registration.email)
        .bind(hashed_password)
        .bind(&user_role)
        .execute(&mut *tx)
        .await
    {
        if is_unique_violation(&e) {
            return error_response(StatusCode::CONFLICT, "An account with this email already exists");
        }
        return internal_error("Failed to insert user", e);
    }
    if let Err(e) = tx.commit().await {
        return internal_error("Failed to commit registration", e);
    }

    info!("User registered with role {}", user_role);
    (
        StatusCode::CREATED,
        Json(serde_json::json!({ "user_id": user_id.to_string(), "role": user_role })),
    )
        .into_response()
}

/// Logs a user in (session cookie) and also returns a JWT.
pub async fn login(mut auth_session: AuthSession<AuthBackend>, Json(creds): Json<Credentials>) -> Response {
    if let Err(errors) = creds.validate() {
        return validation_error(errors);
    }

    let user = match auth_session.authenticate(creds).await {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::UNAUTHORIZED, "Invalid email or password"),
        Err(e) => return internal_error("Authentication error", e),
    };
    if let Err(e) = auth_session.login(&user).await {
        return internal_error("Failed to log in user", e);
    }
    let token = match auth_session.backend.generate_jwt(&user) {
        Ok(token) => token,
        Err(e) => return internal_error("Failed to generate JWT", e),
    };

    debug!("Login successful for user_id: {}", user.id);
    (
        StatusCode::OK,
        [(header::SET_COOKIE, format!("auth_token={token}; HttpOnly; SameSite=Strict; Path=/"))],
        Json(serde_json::json!({ "token": token, "user_id": user.id.to_string(), "role": user.role })),
    )
        .into_response()
}

pub async fn logout(mut auth_session: AuthSession<AuthBackend>) -> Response {
    if let Err(e) = auth_session.logout().await {
        return internal_error("Failed to log out user", e);
    }
    (
        StatusCode::OK,
        [(header::SET_COOKIE, "auth_token=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0".to_string())],
        Json(serde_json::json!({ "message": "Logged out successfully" })),
    )
        .into_response()
}

async fn verify_session(auth_session: AuthSession<AuthBackend>) -> Response {
    match auth_session.user {
        Some(user) => Json(serde_json::json!({ "user_id": user.id.to_string(), "role": user.role }))
            .into_response(),
        None => error_response(StatusCode::UNAUTHORIZED, "Not authenticated"),
    }
}

#[derive(Deserialize, Debug)]
pub struct VerifyTokenPayload {
    pub token: String,
}

pub async fn verify_token(State(state): State<AppState>, Json(payload): Json<VerifyTokenPayload>) -> Response {
    match state.auth_backend.validate_jwt(&payload.token) {
        Ok(claims) => Json(serde_json::json!({ "user_id": claims.user_id() })).into_response(),
        Err(e) => {
            debug!("Token verification failed: {:?}", e);
            error_response(StatusCode::UNAUTHORIZED, "Invalid or expired token")
        }
    }
}

// ---- products ----

pub async fn get_products(Query(params): Query<PaginationParams>, State(state): State<AppState>) -> Response {
    fetch_products(&state, params.limit.unwrap_or(50), params.offset.unwrap_or(0)).await
}

pub async fn list_products(Query(params): Query<PaginationParams>, State(state): State<AppState>) -> Response {
    fetch_products(&state, params.limit.unwrap_or(100), params.offset.unwrap_or(0)).await
}

async fn fetch_products(state: &AppState, limit: i64, offset: i64) -> Response {
    let query = format!("SELECT {PRODUCT_COLUMNS} FROM products ORDER BY created_at, id LIMIT $1 OFFSET $2");
    match sqlx::query_as::<_, Product>(&query)
        .bind(limit.clamp(1, 200))
        .bind(offset.max(0))
        .fetch_all(&state.db_pool)
        .await
    {
        Ok(products) => Json(products).into_response(),
        Err(e) => internal_error("Failed to fetch products", e),
    }
}

pub async fn get_product_by_id(State(state): State<AppState>, Path(id): Path<Uuid>) -> Response {
    let query = format!("SELECT {PRODUCT_COLUMNS} FROM products WHERE id = $1");
    match sqlx::query_as::<_, Product>(&query)
        .bind(id)
        .fetch_optional(&state.db_pool)
        .await
    {
        Ok(Some(product)) => Json(product).into_response(),
        Ok(None) => error_response(StatusCode::NOT_FOUND, "Product not found"),
        Err(e) => internal_error("Failed to fetch product", e),
    }
}

pub async fn delete_product(State(state): State<AppState>, Path(id): Path<Uuid>) -> Response {
    match sqlx::query("DELETE FROM products WHERE id = $1")
        .bind(id)
        .execute(&state.db_pool)
        .await
    {
        Ok(result) if result.rows_affected() > 0 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => error_response(StatusCode::NOT_FOUND, "Product not found"),
        Err(e) if is_foreign_key_violation(&e) => error_response(
            StatusCode::CONFLICT,
            "This product appears in past orders, so it can't be deleted. Set its stock to 0 instead.",
        ),
        Err(e) => internal_error("Failed to delete product", e),
    }
}

/// Returns the lower-cased extension if the file name ends in an allowed image extension.
fn image_extension(file_name: &str) -> Option<String> {
    let ext = std::path::Path::new(file_name).extension()?.to_str()?.to_ascii_lowercase();
    ALLOWED_IMAGE_EXTENSIONS.contains(&ext.as_str()).then_some(ext)
}

pub async fn add_product(State(state): State<AppState>, mut multipart: Multipart) -> Response {
    let mut product = NewProduct {
        name: String::new(),
        description: None,
        price: Decimal::ZERO,
        image_url: None,
        size: None,
        color: None,
        in_stock: None,
    };
    let mut image: Option<(String, axum::body::Bytes)> = None;
    let non_empty = |s: String| {
        let s = s.trim().to_string();
        (!s.is_empty()).then_some(s)
    };

    loop {
        let field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(e) => {
                return error_response(StatusCode::BAD_REQUEST, format!("Invalid form data: {}", e.body_text()));
            }
        };
        let field_name = field.name().unwrap_or_default().to_string();
        if field_name == "image" {
            let Some(file_name) = field.file_name().map(str::to_string) else { continue };
            if file_name.is_empty() {
                continue;
            }
            let Some(ext) = image_extension(&file_name) else {
                return error_response(
                    StatusCode::BAD_REQUEST,
                    format!("Image must be one of: {}", ALLOWED_IMAGE_EXTENSIONS.join(", ")),
                );
            };
            match field.bytes().await {
                Ok(data) if data.len() > MAX_UPLOAD_BYTES => {
                    return error_response(StatusCode::PAYLOAD_TOO_LARGE, "Image is too large (max 10 MB)");
                }
                Ok(data) => image = Some((ext, data)),
                Err(e) => return error_response(StatusCode::BAD_REQUEST, format!("Upload failed: {}", e.body_text())),
            }
            continue;
        }

        let text = match field.text().await {
            Ok(text) => text,
            Err(e) => return error_response(StatusCode::BAD_REQUEST, format!("Invalid form data: {}", e.body_text())),
        };
        match field_name.as_str() {
            "name" => product.name = text.trim().to_string(),
            "description" => product.description = non_empty(text),
            "size" => product.size = non_empty(text),
            "color" => product.color = non_empty(text),
            "price" => match text.trim().parse::<Decimal>() {
                Ok(price) => product.price = price,
                Err(_) => return error_response(StatusCode::BAD_REQUEST, "Price must be a number"),
            },
            "in_stock" => match text.trim().parse::<Decimal>() {
                Ok(stock) => product.in_stock = Some(stock),
                Err(_) => return error_response(StatusCode::BAD_REQUEST, "Stock must be a whole number"),
            },
            _ => {}
        }
    }

    if let Err(errors) = product.validate() {
        return validation_error(errors);
    }

    // Never use the client's file name on disk: generate our own so uploads can't
    // overwrite other files (e.g. "../../something").
    let mut saved_file = None;
    if let Some((ext, data)) = image {
        let file_name = format!("{}.{}", Uuid::new_v4(), ext);
        let path = state.upload_dir.join(&file_name);
        let write = async {
            tokio::fs::create_dir_all(&state.upload_dir).await?;
            tokio::fs::write(&path, &data).await
        };
        if let Err(e) = write.await {
            return internal_error("Failed to save uploaded image", e);
        }
        product.image_url = Some(format!("/uploads/{file_name}"));
        saved_file = Some(path);
    }

    let query = format!(
        "INSERT INTO products (name, description, price, image_url, size, color, in_stock)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {PRODUCT_COLUMNS}"
    );
    match sqlx::query_as::<_, Product>(&query)
        .bind(&product.name)
        .bind(&product.description)
        .bind(product.price)
        .bind(&product.image_url)
        .bind(&product.size)
        .bind(&product.color)
        .bind(product.in_stock.unwrap_or(Decimal::ZERO))
        .fetch_one(&state.db_pool)
        .await
    {
        Ok(row) => {
            info!("Product added: {}", row.name);
            (StatusCode::CREATED, Json(row)).into_response()
        }
        Err(e) => {
            if let Some(path) = saved_file {
                let _ = tokio::fs::remove_file(path).await;
            }
            internal_error("Failed to add product", e)
        }
    }
}

// ---- cart ----

pub async fn get_cart(State(state): State<AppState>, auth_session: AuthSession<AuthBackend>) -> Response {
    let user = current_user(&auth_session);
    match sqlx::query_as::<_, CartItemView>(GET_CART_QUERY)
        .bind(user.id)
        .fetch_all(&state.db_pool)
        .await
    {
        Ok(items) => Json(items).into_response(),
        Err(e) => internal_error("Failed to fetch cart", e),
    }
}

pub async fn add_to_cart(
    State(state): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    Json(payload): Json<AddToCart>,
) -> Response {
    if let Err(errors) = payload.validate() {
        return validation_error(errors);
    }
    let user = current_user(&auth_session);

    let mut tx = match state.db_pool.begin().await {
        Ok(tx) => tx,
        Err(e) => return internal_error("Failed to start transaction", e),
    };

    let stock: Decimal = match sqlx::query_scalar("SELECT in_stock FROM products WHERE id = $1 FOR SHARE")
        .bind(payload.product_id)
        .fetch_optional(&mut *tx)
        .await
    {
        Ok(Some(stock)) => stock,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "Product not found"),
        Err(e) => return internal_error("Failed to check product stock", e),
    };

    let cart_id: i32 = match sqlx::query_scalar(CREATE_OR_GET_CART_QUERY)
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(id) => id,
        Err(e) => return internal_error("Failed to create or get cart", e),
    };

    // Count what's already in the cart, so repeated adds can't exceed the stock.
    let already_in_cart: i32 =
        match sqlx::query_scalar("SELECT quantity FROM cart_items WHERE cart_id = $1 AND product_id = $2")
            .bind(cart_id)
            .bind(payload.product_id)
            .fetch_optional(&mut *tx)
            .await
        {
            Ok(qty) => qty.unwrap_or(0),
            Err(e) => return internal_error("Failed to read cart", e),
        };
    if stock < Decimal::from(already_in_cart + payload.quantity) {
        return error_response(StatusCode::BAD_REQUEST, "Not enough stock for that quantity");
    }

    let item = match sqlx::query_as::<_, CartItem>(ADD_CART_ITEM_QUERY)
        .bind(cart_id)
        .bind(payload.product_id)
        .bind(payload.quantity)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(item) => item,
        Err(e) => return internal_error("Failed to add item to cart", e),
    };
    if let Err(e) = tx.commit().await {
        return internal_error("Failed to commit cart change", e);
    }
    Json(item).into_response()
}

pub async fn remove_cart_item(
    State(state): State<AppState>,
    auth_session: AuthSession<AuthBackend>,
    Path(id): Path<i32>,
) -> Response {
    let user = current_user(&auth_session);
    match sqlx::query(REMOVE_CART_ITEM_QUERY)
        .bind(id)
        .bind(user.id)
        .execute(&state.db_pool)
        .await
    {
        Ok(result) if result.rows_affected() > 0 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => error_response(StatusCode::NOT_FOUND, "Cart item not found"),
        Err(e) => internal_error("Failed to remove cart item", e),
    }
}

// ---- checkout ----

pub async fn checkout(State(state): State<AppState>, auth_session: AuthSession<AuthBackend>) -> Response {
    let user_id = current_user(&auth_session).id;

    // Any early return drops `tx`, which rolls the transaction back.
    let mut tx = match state.db_pool.begin().await {
        Ok(tx) => tx,
        Err(e) => return internal_error("Failed to start checkout", e),
    };

    let items: Vec<(Uuid, i32, Decimal, Decimal)> = match sqlx::query_as(CHECKOUT_ITEMS_QUERY)
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await
    {
        Ok(items) => items,
        Err(e) => return internal_error("Failed to fetch cart items", e),
    };
    if items.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "Cart is empty");
    }

    let mut total = Decimal::ZERO;
    for (product_id, qty, price, stock) in &items {
        if *stock < Decimal::from(*qty) {
            warn!("Insufficient stock for product {product_id} ({qty} needed, {stock} available)");
            return error_response(StatusCode::BAD_REQUEST, "Some items in your cart are no longer in stock");
        }
        total += *price * Decimal::from(*qty);
        if let Err(e) = sqlx::query(DEDUCT_STOCK_QUERY)
            .bind(Decimal::from(*qty))
            .bind(product_id)
            .execute(&mut *tx)
            .await
        {
            return internal_error("Failed to deduct stock", e);
        }
    }

    let order: Order = match sqlx::query_as(CREATE_ORDER_QUERY)
        .bind(user_id)
        .bind(total)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(order) => order,
        Err(e) => return internal_error("Failed to create order", e),
    };

    // Snapshot each line's price at the time of purchase.
    for (product_id, qty, price, _stock) in &items {
        if let Err(e) = sqlx::query(ADD_ORDER_ITEM_QUERY)
            .bind(order.id)
            .bind(product_id)
            .bind(qty)
            .bind(price)
            .execute(&mut *tx)
            .await
        {
            return internal_error("Failed to add order item", e);
        }
    }

    if let Err(e) = sqlx::query(CLEAR_CART_QUERY).bind(user_id).execute(&mut *tx).await {
        return internal_error("Failed to clear cart", e);
    }
    if let Err(e) = tx.commit().await {
        return internal_error("Failed to commit checkout", e);
    }
    info!("Checkout successful for user {}: order id {}", user_id, order.id);
    Json(order).into_response()
}
