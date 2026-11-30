-- Multi-method Two-Factor Authentication (2FA):
-- Supports TOTP (Authenticator App), Security PIN, single-use Backup Codes,
-- and Trusted-Device Approval.

CREATE TABLE IF NOT EXISTS user_2fa_methods (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    method      TEXT NOT NULL CHECK (method IN ('totp', 'pin', 'backup_codes', 'device_approval')),
    secret      TEXT NOT NULL DEFAULT '',
    enabled     BOOLEAN NOT NULL DEFAULT FALSE,
    verified_at TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, method)
);

CREATE TABLE IF NOT EXISTS user_2fa_backup_codes (
    id         UUID PRIMARY KEY,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    code_hash  BYTEA NOT NULL,
    used_at    TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_2fa_backup_codes_user ON user_2fa_backup_codes(user_id);

CREATE TABLE IF NOT EXISTS auth_2fa_challenges (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash  BYTEA NOT NULL UNIQUE,
    device_name TEXT NOT NULL DEFAULT '',
    approved    BOOLEAN NOT NULL DEFAULT FALSE,
    expires_at  TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_2fa_challenges_user ON auth_2fa_challenges(user_id);
