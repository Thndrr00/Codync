CREATE TABLE IF NOT EXISTS api_idempotency(
    caller TEXT NOT NULL, method TEXT NOT NULL, idempotency_key TEXT NOT NULL,
    body_hash TEXT NOT NULL, answer TEXT, created_at INTEGER NOT NULL, expires_at INTEGER NOT NULL,
    PRIMARY KEY(caller, method, idempotency_key));
CREATE INDEX IF NOT EXISTS api_idempotency_age ON api_idempotency(created_at);
