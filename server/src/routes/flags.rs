use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::auth::AuthUser;
use crate::error::{ApiResult, AppError};
use crate::state::AppState;

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlagDto {
    pub key: String,
    pub label: String,
    pub description: String,
    pub scope: String,
    pub enabled: bool,
    pub default_value: Value,
    pub user_enabled: Option<bool>,
    pub user_value: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserFlagPayload {
    pub enabled: bool,
    #[serde(default)]
    pub value: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminUpdateFlagPayload {
    pub enabled: Option<bool>,
    pub label: Option<String>,
    pub description: Option<String>,
    pub scope: Option<String>,
    pub default_value: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminCreateFlagPayload {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_scope")]
    pub scope: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub default_value: Value,
}

fn default_scope() -> String {
    "admin".into()
}

fn default_true() -> bool {
    true
}

fn check_admin_token(state: &AppState, headers: &HeaderMap) -> Result<(), AppError> {
    let expected = state
        .cfg
        .broadcast_admin_token
        .as_deref()
        .or(state.cfg.waitlist_admin_token.as_deref())
        .ok_or(AppError::Forbidden)?;
    let provided = headers
        .get("x-admin-token")
        .and_then(|v| v.to_str().ok())
        .or_else(|| {
            headers
                .get(axum::http::header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
        });
    if provided != Some(expected) {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

/// Effective feature flags for the authenticated user.
/// Returns all global flags merged with the user's `user_visual` overrides.
pub async fn list_user_flags(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Vec<FeatureFlagDto>>> {
    let rows: Vec<FeatureFlagDto> = sqlx::query_as(
        "SELECT f.key, f.label, f.description, f.scope, f.enabled, f.default_value,
                u.enabled AS user_enabled, u.value AS user_value
         FROM feature_flags f
         LEFT JOIN user_feature_flags u
           ON u.flag_key = f.key AND u.user_id = $1
         ORDER BY f.scope DESC, f.key ASC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

/// Toggle or configure a non-destructive `user_visual` feature flag for the current user.
/// Admin-scoped flags cannot be modified here.
pub async fn update_user_flag(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(key): Path<String>,
    Json(payload): Json<UpdateUserFlagPayload>,
) -> ApiResult<Json<FeatureFlagDto>> {
    let flag: Option<(String, bool, Value)> = sqlx::query_as(
        "SELECT scope, enabled, default_value FROM feature_flags WHERE key = $1",
    )
    .bind(&key)
    .fetch_optional(&state.db)
    .await?;

    let (scope, global_enabled, default_value) =
        flag.ok_or(AppError::NotFound)?;

    if scope != "user_visual" {
        return Err(AppError::Forbidden);
    }
    if !global_enabled {
        return Err(AppError::Forbidden);
    }

    let val = payload.value.unwrap_or(default_value);
    sqlx::query(
        "INSERT INTO user_feature_flags (user_id, flag_key, enabled, value, updated_at)
         VALUES ($1, $2, $3, $4, now())
         ON CONFLICT (user_id, flag_key)
         DO UPDATE SET enabled = EXCLUDED.enabled, value = EXCLUDED.value, updated_at = now()",
    )
    .bind(auth.user_id)
    .bind(&key)
    .bind(payload.enabled)
    .bind(&val)
    .execute(&state.db)
    .await?;

    let updated: FeatureFlagDto = sqlx::query_as(
        "SELECT f.key, f.label, f.description, f.scope, f.enabled, f.default_value,
                u.enabled AS user_enabled, u.value AS user_value
         FROM feature_flags f
         LEFT JOIN user_feature_flags u
           ON u.flag_key = f.key AND u.user_id = $1
         WHERE f.key = $2",
    )
    .bind(auth.user_id)
    .bind(&key)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(updated))
}

/// Admin: list all feature flags.
pub async fn admin_list_flags(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<FeatureFlagDto>>> {
    check_admin_token(&state, &headers)?;
    let rows: Vec<FeatureFlagDto> = sqlx::query_as(
        "SELECT key, label, description, scope, enabled, default_value,
                NULL::boolean AS user_enabled, NULL::jsonb AS user_value
         FROM feature_flags
         ORDER BY scope ASC, key ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

/// Admin: update an existing feature flag.
pub async fn admin_update_flag(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(payload): Json<AdminUpdateFlagPayload>,
) -> ApiResult<Json<FeatureFlagDto>> {
    check_admin_token(&state, &headers)?;
    if let Some(ref scope) = payload.scope {
        if scope != "admin" && scope != "user_visual" {
            return Err(AppError::BadRequest(
                "scope must be 'admin' or 'user_visual'".into(),
            ));
        }
    }

    let updated: Option<FeatureFlagDto> = sqlx::query_as(
        "UPDATE feature_flags
         SET enabled = COALESCE($2, enabled),
             label = COALESCE($3, label),
             description = COALESCE($4, description),
             scope = COALESCE($5, scope),
             default_value = COALESCE($6, default_value),
             updated_at = now()
         WHERE key = $1
         RETURNING key, label, description, scope, enabled, default_value,
                   NULL::boolean AS user_enabled, NULL::jsonb AS user_value",
    )
    .bind(&key)
    .bind(payload.enabled)
    .bind(payload.label)
    .bind(payload.description)
    .bind(payload.scope)
    .bind(payload.default_value)
    .fetch_optional(&state.db)
    .await?;

    updated
        .map(Json)
        .ok_or(AppError::NotFound)
}

/// Admin: create a new feature flag.
pub async fn admin_create_flag(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<AdminCreateFlagPayload>,
) -> ApiResult<Json<FeatureFlagDto>> {
    check_admin_token(&state, &headers)?;
    let key = payload.key.trim().to_lowercase();
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(AppError::BadRequest(
            "key must be non-empty alphanumeric/underscore".into(),
        ));
    }
    if payload.scope != "admin" && payload.scope != "user_visual" {
        return Err(AppError::BadRequest(
            "scope must be 'admin' or 'user_visual'".into(),
        ));
    }
    let default_val = if payload.default_value.is_null() {
        serde_json::json!({})
    } else {
        payload.default_value
    };

    let created: FeatureFlagDto = sqlx::query_as(
        "INSERT INTO feature_flags (key, label, description, scope, enabled, default_value)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (key) DO UPDATE
           SET label = EXCLUDED.label,
               description = EXCLUDED.description,
               scope = EXCLUDED.scope,
               enabled = EXCLUDED.enabled,
               default_value = EXCLUDED.default_value,
               updated_at = now()
         RETURNING key, label, description, scope, enabled, default_value,
                   NULL::boolean AS user_enabled, NULL::jsonb AS user_value",
    )
    .bind(&key)
    .bind(payload.label.trim())
    .bind(payload.description.trim())
    .bind(&payload.scope)
    .bind(payload.enabled)
    .bind(default_val)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(created))
}
