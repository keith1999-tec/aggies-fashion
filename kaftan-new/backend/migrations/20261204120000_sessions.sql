-- Login sessions, stored by tower-sessions-sqlx-store (PostgresStore).
-- Matches the table PostgresStore::migrate() would create, so either can run first.
CREATE SCHEMA IF NOT EXISTS tower_sessions;

CREATE TABLE IF NOT EXISTS tower_sessions.session (
    id TEXT PRIMARY KEY NOT NULL,
    data BYTEA NOT NULL,
    expiry_date TIMESTAMPTZ NOT NULL
);

-- Expired sessions are deleted in the background by this column.
CREATE INDEX IF NOT EXISTS session_expiry_date_idx ON tower_sessions.session (expiry_date);
