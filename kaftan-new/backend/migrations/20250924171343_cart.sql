-- Add migration script here
-- cart table (per user session)
CREATE TABLE carts (
    id SERIAL PRIMARY KEY,
    user_id UUID NOT NULL UNIQUE REFERENCES users(id),
    created_at TIMESTAMP DEFAULT NOW()
);
