#[cfg(test)]
mod tests {
    use axum::{http::StatusCode, Router};
    use sqlx::PgPool;
    use crate::{db, routes};

    #[tokio::test]
    async fn test_get_products() {
        let pool = db::connect_db().await;
        let app: Router = routes::create_routes().with_state(pool);

        let client = reqwest::Client::new();
        let res = client
            .get("http://127.0.0.1:800/products")
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: Vec<crate::models::Product> = res.json().await.unwrap();
        assert!(!body.is_empty(), "Expected at least one product");
    }

}