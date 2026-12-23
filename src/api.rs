#![allow(dead_code)]

use reqwest::{Client, Method, StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: Option<u16>,
    pub message: String,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: String,
    pub handle: String,
    pub name: String,
    #[serde(default)]
    pub bio: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub avatar_color: String,
    #[serde(default)]
    pub avatar_initial: String,
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub is_bot: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionDto {
    pub emoji: String,
    #[serde(default)]
    pub user_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplyPreviewDto {
    pub id: String,
    pub author_id: String,
    #[serde(default = "default_plain")]
    pub scheme: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageDto {
    pub id: String,
    pub chat_id: String,
    pub author_id: String,
    #[serde(default = "default_plain")]
    pub scheme: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub sent_at: String,
    #[serde(default)]
    pub reply_to: Option<ReplyPreviewDto>,
    #[serde(default)]
    pub reactions: Vec<ReactionDto>,
    #[serde(default)]
    pub unlock_at: Option<String>,
    #[serde(default)]
    pub sealed: bool,
    #[serde(default)]
    pub edited_at: Option<String>,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub chat_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDto {
    pub id: String,
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub current: bool,
}

fn default_plain() -> String {
    "plain".to_string()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatDto {
    pub id: String,
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub avatar_color: String,
    #[serde(default)]
    pub avatar_initial: String,
    #[serde(default)]
    pub peer_user_id: Option<String>,
    #[serde(default)]
    pub last_message: Option<MessageDto>,
    #[serde(default)]
    pub unread_count: i64,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    pub member_count: i64,
    #[serde(default)]
    pub peer_verified: bool,
    #[serde(default)]
    pub peer_is_bot: bool,
    #[serde(default)]
    pub system_key: Option<String>,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthResponse {
    pub token: String,
    pub user: UserDto,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum LoginOutcome {
    Authenticated(AuthResponse),
    Requires2fa {
        #[serde(rename = "requires2fa")]
        requires_2fa: bool,
        #[serde(rename = "challengeToken")]
        challenge_token: String,
        methods: Vec<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlagDto {
    pub key: String,
    pub label: String,
    pub description: String,
    pub scope: String,
    pub enabled: bool,
    pub default_value: serde_json::Value,
    pub user_enabled: Option<bool>,
    pub user_value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TwoFactorStatusDto {
    pub totp_enabled: bool,
    pub pin_enabled: bool,
    pub backup_codes_remaining: i64,
    pub device_approval_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotpSetupDto {
    pub secret: String,
    pub otpauth_uri: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCodesDto {
    pub codes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CheckHandleResponse {
    pub exists: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientWsMsg {
    Auth {
        token: String,
    },
    Focus {
        chat_id: Option<String>,
    },
    Typing {
        chat_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        preview: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        scheme: Option<String>,
    },
    MarkRead {
        chat_id: String,
        message_id: String,
    },
    Ping,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerWsEvent {
    Ready {
        user_id: String,
    },
    Message {
        message: MessageDto,
    },
    MessageAck {
        #[serde(default)]
        client_tag: Option<String>,
        message: MessageDto,
    },
    MessageUpdated {
        message: MessageDto,
    },
    Read {
        chat_id: String,
        user_id: String,
        message_id: String,
    },
    Typing {
        chat_id: String,
        user_id: String,
        #[serde(default)]
        preview: Option<String>,
        #[serde(default)]
        scheme: Option<String>,
    },
    Presence {
        user_id: String,
        online: bool,
    },
    Focus {
        chat_id: String,
        user_id: String,
        present: bool,
    },
    ChatCreated {
        chat: ChatDto,
    },
    ChatCleared {
        chat_id: String,
    },
    Pong,
    Error {
        #[serde(default)]
        code: String,
        #[serde(default)]
        message: String,
    },
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize)]
struct ErrorBody {
    error: Option<String>,
}

#[derive(Clone)]
pub struct ApiClient {
    http: Client,
}

impl ApiClient {
    pub fn new() -> Self {
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { http }
    }

    async fn request<T: for<'de> Deserialize<'de>>(
        &self,
        base: &str,
        token: Option<&str>,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<T, ApiError> {
        let url = format!("{}{}", base.trim_end_matches('/'), path);
        let mut req = self.http.request(method, &url);
        if let Some(tok) = token {
            req = req.bearer_auth(tok);
        }
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.map_err(|e| ApiError {
            status: None,
            message: format!("Network error: {e}"),
        })?;
        let status = resp.status();
        if !status.is_success() {
            let status_code = status.as_u16();
            let text = resp.text().await.unwrap_or_default();
            let parsed_msg = serde_json::from_str::<ErrorBody>(&text)
                .ok()
                .and_then(|e| e.error)
                .filter(|s| !s.is_empty());
            let message = parsed_msg.unwrap_or_else(|| {
                if status == StatusCode::UNAUTHORIZED {
                    "Invalid handle or seed phrase".to_string()
                } else if !text.is_empty() && text.len() < 160 {
                    text
                } else {
                    format!("Server returned HTTP {status_code}")
                }
            });
            return Err(ApiError {
                status: Some(status_code),
                message,
            });
        }
        resp.json::<T>().await.map_err(|e| ApiError {
            status: Some(status.as_u16()),
            message: format!("Invalid server response: {e}"),
        })
    }

    pub async fn check_handle(
        &self,
        base: &str,
        handle: &str,
    ) -> Result<bool, ApiError> {
        let res: CheckHandleResponse = self
            .request(
                base,
                None,
                Method::POST,
                "/api/auth/check-handle",
                Some(serde_json::json!({ "handle": handle })),
            )
            .await?;
        Ok(res.exists)
    }

    pub async fn register(
        &self,
        base: &str,
        handle: &str,
        name: &str,
        seed_phrase: &str,
    ) -> Result<AuthResponse, ApiError> {
        self.request(
            base,
            None,
            Method::POST,
            "/api/auth/register",
            Some(serde_json::json!({
                "handle": handle,
                "name": name,
                "seedPhrase": seed_phrase,
                "deviceName": device_name(),
            })),
        )
        .await
    }

    pub async fn login(
        &self,
        base: &str,
        handle: &str,
        seed_phrase: &str,
    ) -> Result<LoginOutcome, ApiError> {
        self.request(
            base,
            None,
            Method::POST,
            "/api/auth/login",
            Some(serde_json::json!({
                "handle": handle,
                "seedPhrase": seed_phrase,
                "deviceName": device_name(),
            })),
        )
        .await
    }

    pub async fn verify_2fa(
        &self,
        base: &str,
        challenge_token: &str,
        method: &str,
        code: &str,
    ) -> Result<AuthResponse, ApiError> {
        self.request(
            base,
            None,
            Method::POST,
            "/api/auth/2fa/verify",
            Some(serde_json::json!({
                "challengeToken": challenge_token,
                "method": method,
                "code": code,
            })),
        )
        .await
    }

    pub async fn list_flags(&self, base: &str, token: &str) -> Result<Vec<FeatureFlagDto>, ApiError> {
        self.request(base, Some(token), Method::GET, "/api/flags", None)
            .await
    }

    pub async fn update_user_flag(
        &self,
        base: &str,
        token: &str,
        key: &str,
        enabled: bool,
        value: Option<serde_json::Value>,
    ) -> Result<FeatureFlagDto, ApiError> {
        self.request(
            base,
            Some(token),
            Method::PUT,
            &format!("/api/me/flags/{key}"),
            Some(serde_json::json!({
                "enabled": enabled,
                "value": value,
            })),
        )
        .await
    }

    pub async fn get_2fa_status(
        &self,
        base: &str,
        token: &str,
    ) -> Result<TwoFactorStatusDto, ApiError> {
        self.request(base, Some(token), Method::GET, "/api/me/2fa", None)
            .await
    }

    pub async fn totp_setup(&self, base: &str, token: &str) -> Result<TotpSetupDto, ApiError> {
        self.request(base, Some(token), Method::POST, "/api/me/2fa/totp/setup", None)
            .await
    }

    pub async fn totp_confirm(
        &self,
        base: &str,
        token: &str,
        code: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/me/2fa/totp/confirm",
            Some(serde_json::json!({ "code": code })),
        )
        .await
    }

    pub async fn set_2fa_pin(
        &self,
        base: &str,
        token: &str,
        pin: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/me/2fa/pin",
            Some(serde_json::json!({ "code": pin })),
        )
        .await
    }

    pub async fn regenerate_backup_codes(
        &self,
        base: &str,
        token: &str,
    ) -> Result<BackupCodesDto, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/me/2fa/backup-codes/regenerate",
            None,
        )
        .await
    }

    pub async fn set_device_approval(
        &self,
        base: &str,
        token: &str,
        enabled: bool,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/me/2fa/device-approval",
            Some(serde_json::json!({ "enabled": enabled })),
        )
        .await
    }

    pub async fn disable_2fa_method(
        &self,
        base: &str,
        token: &str,
        method: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::DELETE,
            &format!("/api/me/2fa/{method}"),
            None,
        )
        .await
    }

    pub async fn logout(&self, base: &str, token: &str) -> Result<serde_json::Value, ApiError> {
        self.request(base, Some(token), Method::POST, "/api/auth/logout", None)
            .await
    }

    pub async fn me(&self, base: &str, token: &str) -> Result<UserDto, ApiError> {
        self.request(base, Some(token), Method::GET, "/api/me", None)
            .await
    }

    pub async fn update_me(
        &self,
        base: &str,
        token: &str,
        name: Option<&str>,
        bio: Option<&str>,
        status: Option<&str>,
    ) -> Result<UserDto, ApiError> {
        let mut body = serde_json::Map::new();
        if let Some(n) = name {
            body.insert("name".into(), serde_json::Value::String(n.to_string()));
        }
        if let Some(b) = bio {
            body.insert("bio".into(), serde_json::Value::String(b.to_string()));
        }
        if let Some(st) = status {
            body.insert("status".into(), serde_json::Value::String(st.to_string()));
        }
        self.request(
            base,
            Some(token),
            Method::PATCH,
            "/api/me",
            Some(serde_json::Value::Object(body)),
        )
        .await
    }

    pub async fn list_chats(&self, base: &str, token: &str) -> Result<Vec<ChatDto>, ApiError> {
        self.request(base, Some(token), Method::GET, "/api/chats", None)
            .await
    }

    pub async fn search_users(
        &self,
        base: &str,
        token: &str,
        query: &str,
    ) -> Result<Vec<UserDto>, ApiError> {
        let encoded = urlencoding(query);
        self.request(
            base,
            Some(token),
            Method::GET,
            &format!("/api/users?q={encoded}"),
            None,
        )
        .await
    }

    pub async fn create_dm(
        &self,
        base: &str,
        token: &str,
        user_id: &str,
    ) -> Result<ChatDto, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/chats",
            Some(serde_json::json!({
                "kind": "dm",
                "userId": user_id,
            })),
        )
        .await
    }

    pub async fn create_group(
        &self,
        base: &str,
        token: &str,
        name: &str,
        member_ids: &[String],
    ) -> Result<ChatDto, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/chats",
            Some(serde_json::json!({
                "kind": "group",
                "name": name,
                "memberIds": member_ids,
            })),
        )
        .await
    }

    pub async fn set_chat_muted(
        &self,
        base: &str,
        token: &str,
        chat_id: &str,
        muted: bool,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            &format!("/api/chats/{chat_id}/mute"),
            Some(serde_json::json!({ "muted": muted })),
        )
        .await
    }

    pub async fn clear_chat_history(
        &self,
        base: &str,
        token: &str,
        chat_id: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::DELETE,
            &format!("/api/chats/{chat_id}/history"),
            None,
        )
        .await
    }

    pub async fn list_messages(
        &self,
        base: &str,
        token: &str,
        chat_id: &str,
        limit: usize,
    ) -> Result<Vec<MessageDto>, ApiError> {
        self.request(
            base,
            Some(token),
            Method::GET,
            &format!("/api/chats/{chat_id}/messages?limit={limit}"),
            None,
        )
        .await
    }

    pub async fn send_message(
        &self,
        base: &str,
        token: &str,
        chat_id: &str,
        body: &str,
        client_tag: Option<String>,
        reply_to_id: Option<&str>,
    ) -> Result<MessageDto, ApiError> {
        let mentions_compass = body.to_lowercase().contains("@compass");
        let mut payload = serde_json::json!({
            "scheme": "plain",
            "body": body,
            "clientTag": client_tag,
            "mentionsCompass": mentions_compass,
        });
        if let Some(rid) = reply_to_id {
            payload["replyToId"] = serde_json::Value::String(rid.to_string());
        }
        self.request(
            base,
            Some(token),
            Method::POST,
            &format!("/api/chats/{chat_id}/messages"),
            Some(payload),
        )
        .await
    }

    pub async fn edit_message(
        &self,
        base: &str,
        token: &str,
        message_id: &str,
        body: &str,
    ) -> Result<MessageDto, ApiError> {
        self.request(
            base,
            Some(token),
            Method::PATCH,
            &format!("/api/messages/{message_id}"),
            Some(serde_json::json!({
                "scheme": "plain",
                "body": body,
            })),
        )
        .await
    }

    pub async fn delete_message(
        &self,
        base: &str,
        token: &str,
        message_id: &str,
    ) -> Result<MessageDto, ApiError> {
        self.request(
            base,
            Some(token),
            Method::DELETE,
            &format!("/api/messages/{message_id}"),
            None,
        )
        .await
    }

    pub async fn add_reaction(
        &self,
        base: &str,
        token: &str,
        message_id: &str,
        emoji: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            &format!("/api/messages/{message_id}/reactions"),
            Some(serde_json::json!({ "emoji": emoji })),
        )
        .await
    }

    pub async fn remove_reaction(
        &self,
        base: &str,
        token: &str,
        message_id: &str,
        emoji: &str,
    ) -> Result<serde_json::Value, ApiError> {
        let encoded = urlencoding(emoji);
        self.request(
            base,
            Some(token),
            Method::DELETE,
            &format!("/api/messages/{message_id}/reactions/{encoded}"),
            None,
        )
        .await
    }

    pub async fn search_messages(
        &self,
        base: &str,
        token: &str,
        query: &str,
    ) -> Result<Vec<MessageDto>, ApiError> {
        let encoded = urlencoding(query);
        self.request(
            base,
            Some(token),
            Method::GET,
            &format!("/api/messages/search?q={encoded}"),
            None,
        )
        .await
    }

    pub async fn list_folders(&self, base: &str, token: &str) -> Result<Vec<FolderDto>, ApiError> {
        self.request(base, Some(token), Method::GET, "/api/folders", None)
            .await
    }

    pub async fn list_sessions(&self, base: &str, token: &str) -> Result<Vec<SessionDto>, ApiError> {
        self.request(base, Some(token), Method::GET, "/api/sessions", None)
            .await
    }

    pub async fn revoke_session(
        &self,
        base: &str,
        token: &str,
        session_id: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::DELETE,
            &format!("/api/sessions/{session_id}"),
            None,
        )
        .await
    }

    pub async fn block_user(
        &self,
        base: &str,
        token: &str,
        user_id: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            "/api/blocks",
            Some(serde_json::json!({ "userId": user_id })),
        )
        .await
    }

    pub async fn unblock_user(
        &self,
        base: &str,
        token: &str,
        user_id: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::DELETE,
            &format!("/api/blocks/{user_id}"),
            None,
        )
        .await
    }

    pub async fn mark_read(
        &self,
        base: &str,
        token: &str,
        chat_id: &str,
        message_id: Option<&str>,
    ) -> Result<serde_json::Value, ApiError> {
        self.request(
            base,
            Some(token),
            Method::POST,
            &format!("/api/chats/{chat_id}/read"),
            Some(serde_json::json!({ "messageId": message_id })),
        )
        .await
    }
}

fn device_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos-rune"
    } else if cfg!(target_os = "windows") {
        "windows-rune"
    } else {
        "linux-rune"
    }
}

fn urlencoding(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
