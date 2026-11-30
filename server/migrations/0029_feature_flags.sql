-- Feature flags: global admin-controlled flags and user-toggleable visual flags.
-- `scope` is either 'admin' (critical/system-wide, only toggled by admins) or
-- 'user_visual' (non-destructive, pure visual, saved per-user on the server when
-- the global flag is enabled).

CREATE TABLE IF NOT EXISTS feature_flags (
    key           TEXT PRIMARY KEY,
    label         TEXT NOT NULL,
    description   TEXT NOT NULL DEFAULT '',
    scope         TEXT NOT NULL DEFAULT 'admin' CHECK (scope IN ('admin', 'user_visual')),
    enabled       BOOLEAN NOT NULL DEFAULT TRUE,
    default_value JSONB NOT NULL DEFAULT '{}'::jsonb,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS user_feature_flags (
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    flag_key   TEXT NOT NULL REFERENCES feature_flags(key) ON DELETE CASCADE,
    enabled    BOOLEAN NOT NULL DEFAULT FALSE,
    value      JSONB NOT NULL DEFAULT '{}'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, flag_key)
);

-- Seed default admin flags
INSERT INTO feature_flags (key, label, description, scope, enabled, default_value) VALUES
    ('two_factor_auth', 'Two-Factor Authentication', 'Allow users to enable multi-method 2FA (TOTP, PIN, Backup Codes, Device Approval).', 'admin', TRUE, '{}'::jsonb),
    ('e2ee', 'End-to-End Encryption', 'Enable E2EE key distribution and encrypted messaging.', 'admin', TRUE, '{}'::jsonb),
    ('voice_calls', 'Voice & Video Calls', 'Enable WebRTC calling.', 'admin', TRUE, '{}'::jsonb),
    ('spaces', 'Spaces', 'Enable collaborative Spaces.', 'admin', TRUE, '{}'::jsonb),
    ('canvas', 'Canvas', 'Enable shared Canvas boards.', 'admin', TRUE, '{}'::jsonb),
    ('compass_ai', 'Compass AI', 'Enable Compass AI assistant.', 'admin', TRUE, '{}'::jsonb),
    ('minds', 'Minds', 'Enable autonomous Minds.', 'admin', TRUE, '{}'::jsonb),
    ('bots', 'Bots', 'Enable Bot creation and messaging.', 'admin', TRUE, '{}'::jsonb),
    ('plugins', 'Plugin Store', 'Enable third-party plugins.', 'admin', TRUE, '{}'::jsonb),
    ('custom_emoji', 'Custom Emoji', 'Enable custom emoji uploads and packs.', 'admin', TRUE, '{}'::jsonb)
ON CONFLICT (key) DO NOTHING;

-- Seed default user-toggleable visual flags (non-destructive, saved on server)
INSERT INTO feature_flags (key, label, description, scope, enabled, default_value) VALUES
    ('bio_fonts', 'Bio Fonts', 'Choose a custom typographic style for your profile bio (default, serif, mono, rounded).', 'user_visual', TRUE, '{"font":"default"}'::jsonb),
    ('message_effects', 'Message Effects', 'Render animated text effects on messages.', 'user_visual', TRUE, '{}'::jsonb),
    ('compact_bubbles', 'Compact Bubbles', 'Tighter message bubble padding for higher information density.', 'user_visual', TRUE, '{}'::jsonb),
    ('animated_avatars', 'Animated Avatars', 'Play subtle motion on profile avatars.', 'user_visual', TRUE, '{}'::jsonb),
    ('typing_indicators', 'Typing Indicators', 'Show live typing indicators in chats.', 'user_visual', TRUE, '{}'::jsonb),
    ('read_receipts_ui', 'Read Receipt Ticks', 'Display checkmarks for delivered and read messages.', 'user_visual', TRUE, '{}'::jsonb)
ON CONFLICT (key) DO NOTHING;
