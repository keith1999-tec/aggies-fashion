use axum_login::{
    AuthUser, AuthnBackend, AuthzBackend,
};
use bcrypt::verify;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, FromRow};
use std::sync::Arc;
use jsonwebtoken::{encode, decode, Header, EncodingKey, DecodingKey, Validation};
use chrono::{Utc, Duration};
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: uuid::Uuid,
    pub email: String,
    pub password_hash: String,
    pub role:String, // e.g., "user", "admin"
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
    
}

#[derive(Debug, Clone)]
pub struct AuthBackend {
    pub db_pool: PgPool,
    pub jwt_secret: Arc<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct Credentials {
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    #[validate(length(min = 6, message = "Password must be at least 6 characters long"))]
    pub password: String
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub(crate) sub: String, // User ID (UUID)
    exp: i64 //Expiration timestamp
}

impl Claims {
    pub fn user_id(&self) -> &str {
        &self.sub
    }
}

impl AuthBackend {
    pub fn new (db_pool: PgPool, jwt_secret: String) -> Self {
        Self {
            db_pool,
            jwt_secret: Arc::new(jwt_secret),
        }
    }
}

impl AuthnBackend for AuthBackend {
    type User = User;
    type Credentials = Credentials;
    type Error = sqlx::Error;

    async fn authenticate(
            &self,
            creds: Self::Credentials,
        ) -> Result<Option<Self::User>, Self::Error>{
        let user: Option<User> = sqlx::query_as!(
            User,
            r#"SELECT id, email, password_hash, role FROM users WHERE email = $1"#,
            creds.email
        )
        .fetch_optional(&self.db_pool)
        .await?;
        
        match user {
            Some(user) if verify(&creds.password, &user.password_hash).unwrap_or(false) =>{
                Ok(Some(user))
            }
            _ => Ok(None),
        }
    }

    async fn get_user(
            &self,
            user_id: &<Self::User as AuthUser>::Id,
        ) -> Result<Option<Self::User>, Self::Error> {
        sqlx::query_as!(
            User,
            r#"SELECT id, email, password_hash, role FROM users WHERE id = $1"#,
            *user_id
        )
        .fetch_optional(&self.db_pool)
        .await
    }
}


impl AuthzBackend for AuthBackend {
    type Permission = ();
}

impl AuthUser for User {
    type Id = uuid::Uuid;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }

}

impl AuthBackend {
    pub fn generate_jwt(&self, user: &User) -> Result<String, jsonwebtoken::errors::Error> {
        let claims = Claims {
            sub: user.id.to_string(),
            exp: (Utc::now() + Duration::hours(24)).timestamp(),
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
    }
    pub fn validate_jwt(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let token_data = decode::<Claims> (
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )?;
        Ok(token_data.claims)
    }
}