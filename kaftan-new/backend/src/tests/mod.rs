//! End-to-end tests of the HTTP API against a real Postgres database.
//!
//! `#[sqlx::test]` creates a fresh database for every test and runs all migrations, so
//! DATABASE_URL must point at a Postgres server where that user may create databases:
//!
//!     DATABASE_URL=postgres://aggie:aggie@localhost:5432/kaftan_store cargo test

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    Config, build_app, build_app_with_images,
    storage::{ImageStore, StorageConfig},
};

struct TestApp {
    app: Router,
    upload_dir: std::path::PathBuf,
}

/// The response's status and its body parsed as JSON (Null when empty).
struct Reply {
    status: StatusCode,
    body: Value,
}

impl TestApp {
    fn config() -> Config {
        let upload_dir = std::env::temp_dir().join(format!("kaftan-test-uploads-{}", uuid::Uuid::new_v4()));
        Config {
            frontend_origin: "http://localhost:5173".to_string(),
            storage: StorageConfig::Local { dir: upload_dir.clone() },
            upload_dir,
            cookie_secure: false,
        }
    }

    /// Images stored on local disk (the default backend).
    fn new(pool: PgPool) -> Self {
        let config = Self::config();
        Self { app: build_app(pool, &config), upload_dir: config.upload_dir }
    }

    /// Images stored in the given store instead, e.g. an in-memory stand-in for a cloud bucket.
    fn with_images(pool: PgPool, images: ImageStore) -> Self {
        let config = Self::config();
        Self { app: build_app_with_images(pool, &config, images), upload_dir: config.upload_dir }
    }

    async fn send(&self, req: Request<Body>) -> (Reply, Vec<String>) {
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let cookies = res
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string())
            .collect();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (Reply { status, body }, cookies)
    }

    async fn request(&self, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Reply {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(cookie) = cookie {
            req = req.header(header::COOKIE, cookie);
        }
        let req = match body {
            Some(body) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => req.body(Body::empty()),
        };
        self.send(req.unwrap()).await.0
    }

    async fn register(&self, email: &str, role: &str) -> Reply {
        self.request(
            Method::POST,
            "/register",
            None,
            Some(json!({ "email": email, "password": "password123", "role": role })),
        )
        .await
    }

    /// Registers (if needed) and logs in; returns the Cookie header value for the session.
    async fn login_as(&self, email: &str, role: &str) -> String {
        self.register(email, role).await;
        let req = Request::post("/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "email": email, "password": "password123" }).to_string()))
            .unwrap();
        let (reply, cookies) = self.send(req).await;
        assert_eq!(reply.status, StatusCode::OK, "login failed: {}", reply.body);
        cookies.join("; ")
    }

    async fn first_product(&self) -> Value {
        let reply = self.request(Method::GET, "/products", None, None).await;
        assert_eq!(reply.status, StatusCode::OK);
        reply.body[0].clone()
    }

    async fn add_product_multipart(&self, cookie: &str, image_name: &str) -> Reply {
        let boundary = "XBOUNDARYX";
        let mut body = Vec::new();
        for (name, value) in [("name", "Silk Kaftan"), ("price", "120.50"), ("in_stock", "3")] {
            body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").bytes());
        }
        body.extend(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"{image_name}\"\r\nContent-Type: image/png\r\n\r\n"
            )
            .bytes(),
        );
        body.extend(b"\x89PNG fake image bytes");
        body.extend(format!("\r\n--{boundary}--\r\n").bytes());
        let req = Request::post("/admin/products/add")
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
            .body(Body::from(body))
            .unwrap();
        self.send(req).await.0
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.upload_dir);
    }
}

#[sqlx::test]
async fn products_can_be_listed_and_fetched_by_uuid(pool: PgPool) {
    let app = TestApp::new(pool);
    let product = app.first_product().await;
    let id = product["id"].as_str().unwrap();

    let reply = app.request(Method::GET, &format!("/products/{id}"), None, None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["name"], "Sample Kaftan");

    let missing = app
        .request(Method::GET, &format!("/products/{}", uuid::Uuid::new_v4()), None, None)
        .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn admin_routes_reject_anonymous_and_regular_users(pool: PgPool) {
    let app = TestApp::new(pool);
    let id = app.first_product().await["id"].as_str().unwrap().to_string();
    let delete_uri = format!("/admin/products/{id}");

    let anon = app.request(Method::DELETE, &delete_uri, None, None).await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
    let anon_list = app.request(Method::GET, "/admin/products", None, None).await;
    assert_eq!(anon_list.status, StatusCode::UNAUTHORIZED);

    app.register("admin@example.com", "admin").await;
    let user = app.login_as("user@example.com", "user").await;
    let forbidden = app.request(Method::DELETE, &delete_uri, Some(&user), None).await;
    assert_eq!(forbidden.status, StatusCode::FORBIDDEN);
    let forbidden_add = app.add_product_multipart(&user, "x.png").await;
    assert_eq!(forbidden_add.status, StatusCode::FORBIDDEN);

    // The product is still there.
    let still_there = app.request(Method::GET, &format!("/products/{id}"), None, None).await;
    assert_eq!(still_there.status, StatusCode::OK);
}

#[sqlx::test]
async fn only_the_first_account_can_self_register_as_admin(pool: PgPool) {
    let app = TestApp::new(pool);
    assert_eq!(app.register("first@example.com", "admin").await.status, StatusCode::CREATED);
    assert_eq!(app.register("second@example.com", "admin").await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.register("first@example.com", "user").await.status, StatusCode::CONFLICT);

    // An existing admin may create another admin.
    let admin = app.login_as("first@example.com", "admin").await;
    let reply = app
        .request(
            Method::POST,
            "/register",
            Some(&admin),
            Some(json!({ "email": "third@example.com", "password": "password123", "role": "admin" })),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn cart_and_checkout_require_login(pool: PgPool) {
    let app = TestApp::new(pool);
    let id = app.first_product().await["id"].clone();
    for (method, uri, body) in [
        (Method::GET, "/cart", None),
        (Method::POST, "/cart/add", Some(json!({ "product_id": id, "quantity": 1 }))),
        (Method::DELETE, "/cart/remove/1", None),
        (Method::POST, "/checkout", None),
    ] {
        let reply = app.request(method, uri, None, body).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[sqlx::test]
async fn full_cart_and_checkout_flow(pool: PgPool) {
    let app = TestApp::new(pool);
    let product = app.first_product().await;
    let id = product["id"].as_str().unwrap();
    let user = app.login_as("shopper@example.com", "user").await;

    let add = app
        .request(Method::POST, "/cart/add", Some(&user), Some(json!({ "product_id": id, "quantity": 2 })))
        .await;
    assert_eq!(add.status, StatusCode::OK, "{}", add.body);

    let cart = app.request(Method::GET, "/cart", Some(&user), None).await;
    assert_eq!(cart.status, StatusCode::OK);
    assert_eq!(cart.body.as_array().unwrap().len(), 1);
    assert_eq!(cart.body[0]["quantity"], 2);
    assert_eq!(cart.body[0]["name"], "Sample Kaftan");

    let order = app.request(Method::POST, "/checkout", Some(&user), None).await;
    assert_eq!(order.status, StatusCode::OK, "{}", order.body);
    assert_eq!(order.body["total_amount"], "199.98");
    assert_eq!(order.body["status"], "pending");

    let after = app.request(Method::GET, &format!("/products/{id}"), None, None).await;
    assert_eq!(after.body["in_stock"], "8");
    let cart = app.request(Method::GET, "/cart", Some(&user), None).await;
    assert_eq!(cart.body.as_array().unwrap().len(), 0);

    let empty = app.request(Method::POST, "/checkout", Some(&user), None).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn cannot_add_more_than_is_in_stock(pool: PgPool) {
    let app = TestApp::new(pool);
    let id = app.first_product().await["id"].clone(); // 10 in stock
    let user = app.login_as("shopper@example.com", "user").await;

    let too_many = app
        .request(Method::POST, "/cart/add", Some(&user), Some(json!({ "product_id": id, "quantity": 11 })))
        .await;
    assert_eq!(too_many.status, StatusCode::BAD_REQUEST);

    // Repeated adds are counted together.
    let six = json!({ "product_id": id, "quantity": 6 });
    let first = app.request(Method::POST, "/cart/add", Some(&user), Some(six.clone())).await;
    assert_eq!(first.status, StatusCode::OK);
    let second = app.request(Method::POST, "/cart/add", Some(&user), Some(six)).await;
    assert_eq!(second.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn users_cannot_touch_each_others_carts(pool: PgPool) {
    let app = TestApp::new(pool);
    let id = app.first_product().await["id"].clone();
    let alice = app.login_as("alice@example.com", "user").await;
    let bob = app.login_as("bob@example.com", "user").await;

    let item = app
        .request(Method::POST, "/cart/add", Some(&alice), Some(json!({ "product_id": id, "quantity": 1 })))
        .await;
    let item_id = item.body["id"].as_i64().unwrap();

    let bobs_cart = app.request(Method::GET, "/cart", Some(&bob), None).await;
    assert_eq!(bobs_cart.body.as_array().unwrap().len(), 0);

    let uri = format!("/cart/remove/{item_id}");
    let bob_remove = app.request(Method::DELETE, &uri, Some(&bob), None).await;
    assert_eq!(bob_remove.status, StatusCode::NOT_FOUND);
    let alice_remove = app.request(Method::DELETE, &uri, Some(&alice), None).await;
    assert_eq!(alice_remove.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn admin_upload_ignores_client_file_name(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.login_as("admin@example.com", "admin").await;

    let reply = app.add_product_multipart(&admin, "../../escape.png").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    assert!(reply.body["id"].is_string(), "response must include the new product's id");
    let image_url = reply.body["image_url"].as_str().unwrap();
    assert!(image_url.starts_with("/uploads/") && !image_url.contains(".."), "{image_url}");
    assert!(!app.upload_dir.join("../../escape.png").exists());

    // The uploaded image is served back.
    let res = app
        .app
        .clone()
        .oneshot(Request::get(image_url).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let bad_type = app.add_product_multipart(&admin, "script.html").await;
    assert_eq!(bad_type.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn admin_can_delete_products_but_not_ones_already_ordered(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.login_as("admin@example.com", "admin").await;
    let sample_id = app.first_product().await["id"].as_str().unwrap().to_string();

    // A product nobody has bought can be deleted.
    let new_product = app.add_product_multipart(&admin, "a.png").await;
    let new_id = new_product.body["id"].as_str().unwrap();
    let deleted = app
        .request(Method::DELETE, &format!("/admin/products/{new_id}"), Some(&admin), None)
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    // One that appears in an order can't be, so order history stays intact.
    let user = app.login_as("shopper@example.com", "user").await;
    app.request(Method::POST, "/cart/add", Some(&user), Some(json!({ "product_id": sample_id, "quantity": 1 })))
        .await;
    assert_eq!(app.request(Method::POST, "/checkout", Some(&user), None).await.status, StatusCode::OK);
    let blocked = app
        .request(Method::DELETE, &format!("/admin/products/{sample_id}"), Some(&admin), None)
        .await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn server_errors_do_not_leak_internals(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    pool.close().await;
    let reply = app.request(Method::GET, "/products", None, None).await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    let message = reply.body["error"].as_str().unwrap();
    assert!(!message.contains("Pool") && !message.contains("Database"), "{message}");
}

async fn session_rows(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM tower_sessions.session")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn login_survives_a_server_restart(pool: PgPool) {
    let cookie = {
        let first_server = TestApp::new(pool.clone());
        first_server.login_as("shopper@example.com", "user").await
    };
    assert_eq!(session_rows(&pool).await, 1, "the session should be stored in the database");

    // A brand-new app (as after a restart, or a second server process) still knows the user.
    let second_server = TestApp::new(pool.clone());
    let reply = second_server.request(Method::GET, "/verify-session", Some(&cookie), None).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["role"], "user");
    let cart = second_server.request(Method::GET, "/cart", Some(&cookie), None).await;
    assert_eq!(cart.status, StatusCode::OK);
}

#[sqlx::test]
async fn logout_deletes_the_session(pool: PgPool) {
    let app = TestApp::new(pool.clone());
    let cookie = app.login_as("shopper@example.com", "user").await;
    assert_eq!(session_rows(&pool).await, 1);

    let logout = app.request(Method::POST, "/logout", Some(&cookie), None).await;
    assert_eq!(logout.status, StatusCode::OK);
    assert_eq!(session_rows(&pool).await, 0);

    // The old cookie no longer works.
    let reply = app.request(Method::GET, "/verify-session", Some(&cookie), None).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn session_cookie_lasts_beyond_the_browser_session(pool: PgPool) {
    let app = TestApp::new(pool);
    app.register("shopper@example.com", "user").await;
    let req = Request::post("/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "email": "shopper@example.com", "password": "password123" }).to_string()))
        .unwrap();
    let res = app.app.clone().oneshot(req).await.unwrap();
    let session_cookie = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .find(|c| c.starts_with("id="))
        .expect("session cookie");
    assert!(session_cookie.contains("Max-Age=604800"), "{session_cookie}"); // 7 days
    assert!(session_cookie.contains("HttpOnly"), "{session_cookie}");
}

#[sqlx::test]
async fn login_uses_only_the_session_cookie(pool: PgPool) {
    let app = TestApp::new(pool);
    app.register("shopper@example.com", "user").await;
    let req = Request::post("/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "email": "shopper@example.com", "password": "password123" }).to_string()))
        .unwrap();
    let (reply, cookies) = app.send(req).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.body.get("token").is_none(), "no JWT in the response: {}", reply.body);
    assert_eq!(reply.body["role"], "user");
    assert_eq!(cookies.len(), 1, "only the session cookie: {cookies:?}");
    assert!(cookies[0].starts_with("id="), "{cookies:?}");

    let gone = app
        .request(Method::POST, "/verify-token", None, Some(json!({ "token": "anything" })))
        .await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn deleting_a_product_deletes_its_local_image(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.login_as("admin@example.com", "admin").await;
    let product = app.add_product_multipart(&admin, "photo.png").await;
    let image_url = product.body["image_url"].as_str().unwrap();
    let file = app.upload_dir.join(image_url.strip_prefix("/uploads/").unwrap());
    assert!(file.exists(), "{}", file.display());

    let id = product.body["id"].as_str().unwrap();
    let deleted = app.request(Method::DELETE, &format!("/admin/products/{id}"), Some(&admin), None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert!(!file.exists(), "image file should be removed with its product");
}

#[sqlx::test]
async fn cloud_storage_uploads_get_public_urls_and_headers(pool: PgPool) {
    use object_store::{Attribute, ObjectStoreExt, memory::InMemory, path::Path};

    let images = ImageStore::new(std::sync::Arc::new(InMemory::new()), "https://cdn.example.com/", true);
    let app = TestApp::with_images(pool, images.clone());
    let admin = app.login_as("admin@example.com", "admin").await;

    let product = app.add_product_multipart(&admin, "../photo.PNG").await;
    assert_eq!(product.status, StatusCode::CREATED, "{}", product.body);
    let image_url = product.body["image_url"].as_str().unwrap();
    let key = image_url
        .strip_prefix("https://cdn.example.com/products/")
        .unwrap_or_else(|| panic!("unexpected image URL {image_url}"));
    assert!(key.ends_with(".png") && !key.contains(".."), "{key}");

    // The bucket holds the uploaded bytes, with headers so browsers and CDNs treat it right.
    let path = Path::from(format!("products/{key}"));
    let stored = images.inner().get(&path).await.expect("image should be in the bucket");
    assert_eq!(stored.attributes.get(&Attribute::ContentType).map(|v| v.as_ref()), Some("image/png"));
    assert_eq!(
        stored.attributes.get(&Attribute::CacheControl).map(|v| v.as_ref()),
        Some("public, max-age=31536000, immutable")
    );
    assert_eq!(stored.bytes().await.unwrap().as_ref(), b"\x89PNG fake image bytes");

    // Deleting the product removes the image from the bucket too.
    let id = product.body["id"].as_str().unwrap();
    let deleted = app.request(Method::DELETE, &format!("/admin/products/{id}"), Some(&admin), None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert!(images.inner().head(&path).await.is_err(), "image should be deleted from the bucket");
}
