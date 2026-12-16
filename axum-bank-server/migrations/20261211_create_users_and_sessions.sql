CREATE TABLE users(
  id UUID PRIMARY KEY,
  email TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  password_hash TEXT NOT NULL,
  failed_login_attempts INTEGER NOT NULL DEFAULT 0,
  locked_until TIMESTAMPZ,
  created_at TIMESTAMPZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPZ NOT NULL DEFAULT NOW(),

  CONSTRAINT users_name_length CHECK (length(name) BETWEEN 1 AND 100),
  CONSTRAINT users_failed_login_attempts_non_negative CHECK (failed_login_attempts >= 0),
  -- Emails are stored normalized so the UNIQUE constraint is case-insensitive
  CONSTRAINT users_email_normalized CHECK (email = lower(email) AND length(email) BETWEEN 3 AND 50)
);

CREATE TABLE sessions(
  id UUID PRIMARY KEY,
  user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  token_hash BYTEA NOT NULL UNIQUE,
  created_at TIMESTAMPZ NOT NULL,
  last_seen_at TIMESTAMPZ NOT NULL,
  expires_at TIMESTAMPZ NOT NULL,
  CONSTRAINT sessions_token_hash_length CHECK (octet_length(token_hash) = 32),
  CONSTRAINT sessions_expiry_after_creation CHECK (expires_at > created_at)
);

CREATE INDEX idx_sessions_user_id ON sessions (user_id);
CREATE INDEX idx_sessions_expires_at ON sessions (expires_at);
