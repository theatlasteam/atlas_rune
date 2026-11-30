use axum::extract::{Path, State};
use axum::Json;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64URL;
use base64::Engine;
use chrono::{Duration as ChronoDuration, Utc};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::{AuthResponse, AuthUser, USER_COLUMNS, create_session, hash_password, verify_password};
use crate::error::{ApiResult, AppError};
use crate::models::UserRow;
use crate::state::AppState;

type HmacSha1 = Hmac<Sha1>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TwoFactorStatusDto {
    pub totp_enabled: bool,
    pub pin_enabled: bool,
    pub backup_codes_remaining: i64,
    pub device_approval_enabled: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotpSetupDto {
    pub secret: String,
    pub otpauth_uri: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodePayload {
    pub code: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TogglePayload {
    pub enabled: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCodesDto {
    pub codes: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verify2faPayload {
    pub challenge_token: String,
    pub method: String,
    #[serde(default)]
    pub code: String,
}

const BASE32_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn base32_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer: u32 = 0;
    let mut bits_left = 0;
    for &b in data {
        buffer = (buffer << 8) | (b as u32);
        bits_left += 8;
        while bits_left >= 5 {
            bits_left -= 5;
            let idx = ((buffer >> bits_left) & 0x1f) as usize;
            out.push(BASE32_ALPHABET[idx] as char);
        }
    }
    if bits_left > 0 {
        let idx = ((buffer << (5 - bits_left)) & 0x1f) as usize;
        out.push(BASE32_ALPHABET[idx] as char);
    }
    out
}

fn base32_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits_left = 0;
    for ch in input.trim().bytes() {
        if ch == b'=' || ch == b' ' || ch == b'-' {
            continue;
        }
        let val = match ch.to_ascii_uppercase() {
            b'A'..=b'Z' => ch.to_ascii_uppercase() - b'A',
            b'2'..=b'7' => ch - b'2' + 26,
            _ => return None,
        };
        buffer = (buffer << 5) | (val as u32);
        bits_left += 5;
        if bits_left >= 8 {
            bits_left -= 8;
            out.push(((buffer >> bits_left) & 0xff) as u8);
        }
    }
    Some(out)
}

fn compute_totp(secret_bytes: &[u8], counter: u64) -> u32 {
    let mut mac = HmacSha1::new_from_slice(secret_bytes).expect("HMAC accepts any key length");
    mac.update(&counter.to_be_bytes());
    let result = mac.finalize().into_bytes();
    let offset = (result[19] & 0x0f) as usize;
    let code = ((result[offset] as u32 & 0x7f) << 24)
        | ((result[offset + 1] as u32) << 16)
        | ((result[offset + 2] as u32) << 8)
        | (result[offset + 3] as u32);
    code % 1_000_000
}

fn verify_totp_code(secret_b32: &str, code: &str) -> bool {
    let Some(secret_bytes) = base32_decode(secret_b32) else {
        return false;
    };
    let Ok(parsed) = code.trim().parse::<u32>() else {
        return false;
    };
    let now_secs = Utc::now().timestamp() as u64;
    let step = now_secs / 30;
    // Allow +/- 1 time step (30s) for clock skew.
    for delta in [-1i64, 0, 1] {
        let ctr = (step as i64 + delta).max(0) as u64;
        if compute_totp(&secret_bytes, ctr) == parsed {
            return true;
        }
    }
    false
}

/// Get all configured 2FA methods for the authenticated user.
pub async fn get_status(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<TwoFactorStatusDto>> {
    let rows: Vec<(String, bool)> = sqlx::query_as(
        "SELECT method, enabled FROM user_2fa_methods WHERE user_id = $1",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    let mut totp_enabled = false;
    let mut pin_enabled = false;
    let mut device_approval_enabled = false;
    for (m, e) in rows {
        match m.as_str() {
            "totp" => totp_enabled = e,
            "pin" => pin_enabled = e,
            "device_approval" => device_approval_enabled = e,
            _ => {}
        }
    }

    let backup_codes_remaining: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM user_2fa_backup_codes WHERE user_id = $1 AND used_at IS NULL",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(TwoFactorStatusDto {
        totp_enabled,
        pin_enabled,
        backup_codes_remaining,
        device_approval_enabled,
    }))
}

/// Step 1: Generate a new TOTP secret and otpauth:// URI (not yet enabled).
pub async fn totp_setup(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<TotpSetupDto>> {
    let mut raw = [0u8; 20];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    let secret = base32_encode(&raw);

    let handle: String = sqlx::query_scalar("SELECT handle FROM users WHERE id = $1")
        .bind(auth.user_id)
        .fetch_one(&state.db)
        .await?;

    sqlx::query(
        "INSERT INTO user_2fa_methods (user_id, method, secret, enabled, updated_at)
         VALUES ($1, 'totp', $2, FALSE, now())
         ON CONFLICT (user_id, method)
         DO UPDATE SET secret = EXCLUDED.secret, enabled = FALSE, updated_at = now()",
    )
    .bind(auth.user_id)
    .bind(&secret)
    .execute(&state.db)
    .await?;

    let otpauth_uri = format!(
        "otpauth://totp/Atlas:{}?secret={}&issuer=Atlas&digits=6&period=30",
        handle, secret
    );

    Ok(Json(TotpSetupDto {
        secret,
        otpauth_uri,
    }))
}

/// Step 2: Verify the 6-digit TOTP code and activate TOTP 2FA.
pub async fn totp_confirm(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CodePayload>,
) -> ApiResult<Json<serde_json::Value>> {
    let secret: Option<String> = sqlx::query_scalar(
        "SELECT secret FROM user_2fa_methods WHERE user_id = $1 AND method = 'totp'",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    let secret = secret.ok_or_else(|| AppError::BadRequest("TOTP not initialized".into()))?;
    if !verify_totp_code(&secret, &payload.code) {
        return Err(AppError::BadRequest("invalid authenticator code".into()));
    }

    sqlx::query(
        "UPDATE user_2fa_methods
         SET enabled = TRUE, verified_at = now(), updated_at = now()
         WHERE user_id = $1 AND method = 'totp'",
    )
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}

/// Set or update a 6-digit Security PIN for 2FA.
pub async fn set_pin(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CodePayload>,
) -> ApiResult<Json<serde_json::Value>> {
    let pin = payload.code.trim();
    if pin.len() != 6 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::BadRequest("PIN must be exactly 6 digits".into()));
    }
    let hash = hash_password(pin.to_string()).await?;
    sqlx::query(
        "INSERT INTO user_2fa_methods (user_id, method, secret, enabled, verified_at, updated_at)
         VALUES ($1, 'pin', $2, TRUE, now(), now())
         ON CONFLICT (user_id, method)
         DO UPDATE SET secret = EXCLUDED.secret, enabled = TRUE, verified_at = now(), updated_at = now()",
    )
    .bind(auth.user_id)
    .bind(&hash)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}

/// Generate 8 fresh single-use backup recovery codes.
pub async fn regenerate_backup_codes(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<BackupCodesDto>> {
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM user_2fa_backup_codes WHERE user_id = $1")
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?;

    let mut codes = Vec::with_capacity(8);
    for _ in 0..8 {
        let mut bytes = [0u8; 5];
        rand::rngs::OsRng.fill_bytes(&mut bytes);
        let hex: String = bytes.iter().map(|b| format!("{:02X}", b)).collect();
        let formatted = format!("{}-{}", &hex[..5], &hex[5..]);
        let hash = Sha256::digest(formatted.as_bytes()).to_vec();
        sqlx::query(
            "INSERT INTO user_2fa_backup_codes (id, user_id, code_hash) VALUES ($1, $2, $3)",
        )
        .bind(Uuid::new_v4())
        .bind(auth.user_id)
        .bind(&hash)
        .execute(&mut *tx)
        .await?;
        codes.push(formatted);
    }

    sqlx::query(
        "INSERT INTO user_2fa_methods (user_id, method, secret, enabled, verified_at, updated_at)
         VALUES ($1, 'backup_codes', '', TRUE, now(), now())
         ON CONFLICT (user_id, method)
         DO UPDATE SET enabled = TRUE, verified_at = now(), updated_at = now()",
    )
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(BackupCodesDto { codes }))
}

/// Enable or disable trusted-device approval 2FA.
pub async fn set_device_approval(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<TogglePayload>,
) -> ApiResult<Json<serde_json::Value>> {
    sqlx::query(
        "INSERT INTO user_2fa_methods (user_id, method, secret, enabled, verified_at, updated_at)
         VALUES ($1, 'device_approval', '', $2, now(), now())
         ON CONFLICT (user_id, method)
         DO UPDATE SET enabled = EXCLUDED.enabled, updated_at = now()",
    )
    .bind(auth.user_id)
    .bind(payload.enabled)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}

/// Disable a 2FA method.
pub async fn disable_method(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(method): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    if !matches!(
        method.as_str(),
        "totp" | "pin" | "backup_codes" | "device_approval"
    ) {
        return Err(AppError::BadRequest("unknown 2FA method".into()));
    }
    sqlx::query("UPDATE user_2fa_methods SET enabled = FALSE, updated_at = now() WHERE user_id = $1 AND method = $2")
        .bind(auth.user_id)
        .bind(&method)
        .execute(&state.db)
        .await?;
    if method == "backup_codes" {
        sqlx::query("DELETE FROM user_2fa_backup_codes WHERE user_id = $1")
            .bind(auth.user_id)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// Helper called by `auth::login` to check if a user has any 2FA method enabled.
/// If so, creates a 5-minute challenge and returns `(challenge_token, available_methods)`.
pub async fn maybe_create_challenge(
    state: &AppState,
    user_id: Uuid,
    device_name: &str,
) -> Result<Option<(String, Vec<String>)>, AppError> {
    let methods: Vec<String> = sqlx::query_scalar(
        "SELECT method FROM user_2fa_methods WHERE user_id = $1 AND enabled = TRUE",
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await?;

    if methods.is_empty() {
        return Ok(None);
    }

    let mut raw = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    let token = B64URL.encode(raw);
    let hash = Sha256::digest(token.as_bytes()).to_vec();
    let expires = Utc::now() + ChronoDuration::minutes(5);

    sqlx::query(
        "INSERT INTO auth_2fa_challenges (id, user_id, token_hash, device_name, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(&hash)
    .bind(device_name)
    .bind(expires)
    .execute(&state.db)
    .await?;

    Ok(Some((token, methods)))
}

/// Complete login by verifying a 2FA challenge with one of the user's enabled methods.
pub async fn verify_challenge(
    State(state): State<AppState>,
    Json(payload): Json<Verify2faPayload>,
) -> ApiResult<Json<AuthResponse>> {
    let hash = Sha256::digest(payload.challenge_token.as_bytes()).to_vec();
    let row: Option<(Uuid, Uuid, String, bool)> = sqlx::query_as(
        "SELECT id, user_id, device_name, approved
         FROM auth_2fa_challenges
         WHERE token_hash = $1 AND expires_at > now()",
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await?;

    let (challenge_id, user_id, device_name, approved) =
        row.ok_or_else(|| AppError::Unauthorized)?;

    let ok = match payload.method.as_str() {
        "totp" => {
            let secret: Option<String> = sqlx::query_scalar(
                "SELECT secret FROM user_2fa_methods WHERE user_id = $1 AND method = 'totp' AND enabled = TRUE",
            )
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;
            secret
                .map(|s| verify_totp_code(&s, &payload.code))
                .unwrap_or(false)
        }
        "pin" => {
            let secret: Option<String> = sqlx::query_scalar(
                "SELECT secret FROM user_2fa_methods WHERE user_id = $1 AND method = 'pin' AND enabled = TRUE",
            )
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;
            if let Some(h) = secret {
                verify_password(payload.code.trim().to_string(), h).await?
            } else {
                false
            }
        }
        "backup_codes" => {
            let code_norm = payload.code.trim().to_uppercase();
            let code_hash = Sha256::digest(code_norm.as_bytes()).to_vec();
            let used: Option<Uuid> = sqlx::query_scalar(
                "UPDATE user_2fa_backup_codes
                 SET used_at = now()
                 WHERE user_id = $1 AND code_hash = $2 AND used_at IS NULL
                 RETURNING id",
            )
            .bind(user_id)
            .bind(&code_hash)
            .fetch_optional(&state.db)
            .await?;
            used.is_some()
        }
        "device_approval" => approved,
        _ => return Err(AppError::BadRequest("unsupported 2FA method".into())),
    };

    if !ok {
        return Err(AppError::Unauthorized);
    }

    sqlx::query("DELETE FROM auth_2fa_challenges WHERE id = $1")
        .bind(challenge_id)
        .execute(&state.db)
        .await?;

    let user: UserRow = sqlx::query_as(&format!("SELECT {USER_COLUMNS} FROM users WHERE id = $1"))
        .bind(user_id)
        .fetch_one(&state.db)
        .await?;
    let token = create_session(&state, user.id, Some(device_name)).await?;
    Ok(Json(AuthResponse {
        token,
        user: user.into(),
    }))
}

/// Approve a pending device-approval 2FA challenge from an already-authenticated session.
pub async fn approve_challenge(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(challenge_id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    let updated = sqlx::query(
        "UPDATE auth_2fa_challenges
         SET approved = TRUE
         WHERE id = $1 AND user_id = $2 AND expires_at > now()",
    )
    .bind(challenge_id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}
