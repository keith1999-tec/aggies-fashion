use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

// Custom validator to ensure price is positive
pub fn validate_positive_price(price: &Decimal) -> Result<(), ValidationError> {
    if *price <= Decimal::ZERO {
        let mut err = ValidationError::new("price");
        err.message = Some("Price must be a positive value".into());
        return Err(err);
    }
    Ok(())
}

// Custom validator to ensure role is either "admin" or "user"
pub fn validate_role(role: &String) -> Result<(), ValidationError> {
    if role != "admin" && role != "user" {
        let mut err = ValidationError::new("role");
        err.message = Some("Role must be either 'admin' or 'user'".into());
        return Err(err);
    }
    
    Ok(())
}

// Custom validator to ensure stock is a whole, non-negative number
pub fn validate_stock(stock: &Decimal) -> Result<(), ValidationError> {
    if *stock < Decimal::ZERO || !stock.fract().is_zero() {
        let mut err = ValidationError::new("in_stock");
        err.message = Some("Stock must be a whole number of zero or more".into());
        return Err(err);
        
    }
    Ok(())
}

#[derive(Debug, Deserialize, Validate)]
pub struct Registration {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
    #[validate(custom (function= "validate_role"))]
    pub role: Option<String>, // e.g., "user", "admin"
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub image_url: Option<String>,
    pub size: Option<String>,
    pub color: Option<String>,
    pub in_stock: Decimal,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Validate)]
pub struct NewProduct {
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    #[validate(custom (function="validate_positive_price"))]
    pub price: Decimal,
    pub image_url: Option<String>,
    #[validate(length(max = 50))]
    pub size: Option<String>,
    #[validate(length(max = 50))]
    pub color: Option<String>,
    #[validate(custom (function="validate_stock"))]
    pub in_stock: Option<Decimal>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CartItem {
    pub id: i32,
    pub cart_id: i32,
    pub product_id: Uuid,
    pub quantity: i32,
}

/// A cart line joined with the product it refers to, for display.
#[derive(Serialize, sqlx::FromRow)]
pub struct CartItemView {
    pub id: i32,
    pub product_id: Uuid,
    pub quantity: i32,
    pub name: String,
    pub price: Decimal,
    pub image_url: Option<String>,
    pub in_stock: Decimal,
}

/// The cart owner is always the logged-in user, never a value from the request.
#[derive(Deserialize, Serialize, Validate)]
pub struct AddToCart {
    pub product_id: Uuid,
    #[validate(range(min = 1, max = 100, message = "Quantity must be between 1 and 100"))]
    pub quantity: i32,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Order {
    pub id: i32,
    pub user_id: Uuid,
    pub total_amount: Decimal,
    pub status: String,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
