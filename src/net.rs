#![allow(dead_code)]

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use rune::AppHandle;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::api::{
    ApiClient, ApiError, AuthResponse, BackupCodesDto, ChatDto, ClientWsMsg, FeatureFlagDto,
    FolderDto, LoginOutcome, MessageDto, ServerWsEvent, SessionDto, TotpSetupDto,
    TwoFactorStatusDto, UserDto,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Offline,
    Connecting,
    Online,
    Reconnecting,
}

impl ConnectionState {
    pub fn label(self) -> &'static str {
        match self {
            ConnectionState::Offline => "Offline",
            ConnectionState::Connecting => "Connecting",
            ConnectionState::Online => "Online",
            ConnectionState::Reconnecting => "Reconnecting",
        }
    }
}

#[derive(Debug)]
pub enum NetCmd {
    RestoreSession {
        base: String,
        token: String,
    },
    CheckHandle {
        base: String,
        handle: String,
    },
    Register {
        base: String,
        handle: String,
        name: String,
        seed_phrase: String,
    },
    Login {
        base: String,
        handle: String,
        seed_phrase: String,
    },
    Logout {
        base: String,
        token: String,
    },
    LoadChats {
        base: String,
        token: String,
    },
    LoadMessages {
        base: String,
        token: String,
        chat_id: String,
    },
    SendMessage {
        base: String,
        token: String,
        chat_id: String,
        body: String,
        client_tag: String,
        reply_to_id: Option<String>,
    },
    EditMessage {
        base: String,
        token: String,
        chat_id: String,
        message_id: String,
        body: String,
    },
    DeleteMessage {
        base: String,
        token: String,
        chat_id: String,
        message_id: String,
    },
    ToggleReaction {
        base: String,
        token: String,
        chat_id: String,
        message_id: String,
        emoji: String,
        remove: bool,
    },
    SearchMessages {
        base: String,
        token: String,
        query: String,
    },
    SetChatMuted {
        base: String,
        token: String,
        chat_id: String,
        muted: bool,
    },
    ClearChatHistory {
        base: String,
        token: String,
        chat_id: String,
    },
    CreateGroup {
        base: String,
        token: String,
        name: String,
        member_ids: Vec<String>,
    },
    LoadFolders {
        base: String,
        token: String,
    },
    LoadSessions {
        base: String,
        token: String,
    },
    RevokeSession {
        base: String,
        token: String,
        session_id: String,
    },
    BlockUser {
        base: String,
        token: String,
        user_id: String,
    },
    MarkRead {
        base: String,
        token: String,
        chat_id: String,
        message_id: Option<String>,
    },
    SearchUsers {
        base: String,
        token: String,
        query: String,
    },
    CreateDm {
        base: String,
        token: String,
        user_id: String,
    },
    ConnectWs {
        ws_url: String,
        token: String,
    },
    DisconnectWs,
    SendWs(ClientWsMsg),
    Verify2fa {
        base: String,
        challenge_token: String,
        method: String,
        code: String,
    },
    LoadFlags {
        base: String,
        token: String,
    },
    UpdateUserFlag {
        base: String,
        token: String,
        key: String,
        enabled: bool,
        value: Option<serde_json::Value>,
    },
    Load2faStatus {
        base: String,
        token: String,
    },
    TotpSetup {
        base: String,
        token: String,
    },
    TotpConfirm {
        base: String,
        token: String,
        code: String,
    },
    Set2faPin {
        base: String,
        token: String,
        pin: String,
    },
    RegenerateBackupCodes {
        base: String,
        token: String,
    },
    SetDeviceApproval {
        base: String,
        token: String,
        enabled: bool,
    },
    Disable2faMethod {
        base: String,
        token: String,
        method: String,
    },
    UpdateProfile {
        base: String,
        token: String,
        name: Option<String>,
        bio: Option<String>,
        status: Option<String>,
    },
}

#[derive(Debug)]
pub enum NetEvent {
    SessionRestored(Result<UserDto, ApiError>),
    HandleChecked {
        handle: String,
        result: Result<bool, ApiError>,
    },
    AuthResult(Result<AuthResponse, ApiError>),
    LoginRequires2fa {
        challenge_token: String,
        methods: Vec<String>,
    },
    FlagsLoaded(Result<Vec<FeatureFlagDto>, ApiError>),
    FlagUpdated(Result<FeatureFlagDto, ApiError>),
    TwoFactorStatusLoaded(Result<TwoFactorStatusDto, ApiError>),
    TotpSetupReady(Result<TotpSetupDto, ApiError>),
    TwoFactorActionDone(Result<(), ApiError>),
    BackupCodesGenerated(Result<BackupCodesDto, ApiError>),
    ProfileUpdated(Result<UserDto, ApiError>),
    LoggedOut,
    ChatsLoaded(Result<Vec<ChatDto>, ApiError>),
    MessagesLoaded {
        chat_id: String,
        result: Result<Vec<MessageDto>, ApiError>,
    },
    MessageSent {
        chat_id: String,
        result: Result<MessageDto, ApiError>,
    },
    MessageEdited {
        chat_id: String,
        result: Result<MessageDto, ApiError>,
    },
    MessageDeleted {
        chat_id: String,
        result: Result<MessageDto, ApiError>,
    },
    MessagesSearched(Result<Vec<MessageDto>, ApiError>),
    ChatMuted {
        chat_id: String,
        muted: bool,
        result: Result<(), ApiError>,
    },
    ChatHistoryCleared {
        chat_id: String,
        result: Result<(), ApiError>,
    },
    FoldersLoaded(Result<Vec<FolderDto>, ApiError>),
    SessionsLoaded(Result<Vec<SessionDto>, ApiError>),
    SessionRevoked {
        session_id: String,
        result: Result<(), ApiError>,
    },
    UserBlocked {
        user_id: String,
        result: Result<(), ApiError>,
    },
    UsersFound(Result<Vec<UserDto>, ApiError>),
    DmCreated(Result<ChatDto, ApiError>),
    GroupCreated(Result<ChatDto, ApiError>),
    WsStatus(ConnectionState),
    WsEvent(ServerWsEvent),
}

#[derive(Clone)]
pub struct NetClient {
    tx: UnboundedSender<NetCmd>,
}

impl NetClient {
    pub fn spawn<S, F>(handle: AppHandle<S>, apply: F) -> Self
    where
        S: 'static,
        F: Fn(&mut S, NetEvent) + Send + Sync + Clone + 'static,
    {
        let (tx, rx) = mpsc::unbounded_channel();
        std::thread::Builder::new()
            .name("atlas-net".into())
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("failed to start tokio runtime");
                rt.block_on(run_loop(rx, handle, apply));
            })
            .expect("failed to spawn atlas-net thread");
        Self { tx }
    }

    pub fn send(&self, cmd: NetCmd) {
        let _ = self.tx.send(cmd);
    }
}

fn dispatch<S, F>(handle: &AppHandle<S>, apply: &F, event: NetEvent)
where
    S: 'static,
    F: Fn(&mut S, NetEvent) + Send + Sync + Clone + 'static,
{
    let apply = apply.clone();
    handle.update(move |s, _tx| apply(s, event));
}

async fn run_loop<S, F>(
    mut rx: UnboundedReceiver<NetCmd>,
    handle: AppHandle<S>,
    apply: F,
) where
    S: 'static,
    F: Fn(&mut S, NetEvent) + Send + Sync + Clone + 'static,
{
    let api = ApiClient::new();
    let mut ws_task: Option<JoinHandle<()>> = None;
    let mut ws_out_tx: Option<UnboundedSender<ClientWsMsg>> = None;

    while let Some(cmd) = rx.recv().await {
        match cmd {
            NetCmd::RestoreSession { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.me(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::SessionRestored(res));
                });
            }
            NetCmd::CheckHandle { base, handle: user_handle } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.check_handle(&base, &user_handle).await;
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::HandleChecked {
                            handle: user_handle,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::Register {
                base,
                handle: user_handle,
                name,
                seed_phrase,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.register(&base, &user_handle, &name, &seed_phrase).await;
                    dispatch(&handle, &apply, NetEvent::AuthResult(res));
                });
            }
            NetCmd::Login {
                base,
                handle: user_handle,
                seed_phrase,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    match api.login(&base, &user_handle, &seed_phrase).await {
                        Ok(LoginOutcome::Authenticated(auth)) => {
                            dispatch(&handle, &apply, NetEvent::AuthResult(Ok(auth)));
                        }
                        Ok(LoginOutcome::Requires2fa {
                            challenge_token,
                            methods,
                            ..
                        }) => {
                            dispatch(
                                &handle,
                                &apply,
                                NetEvent::LoginRequires2fa {
                                    challenge_token,
                                    methods,
                                },
                            );
                        }
                        Err(e) => {
                            dispatch(&handle, &apply, NetEvent::AuthResult(Err(e)));
                        }
                    }
                });
            }
            NetCmd::Verify2fa {
                base,
                challenge_token,
                method,
                code,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.verify_2fa(&base, &challenge_token, &method, &code).await;
                    dispatch(&handle, &apply, NetEvent::AuthResult(res));
                });
            }
            NetCmd::LoadFlags { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.list_flags(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::FlagsLoaded(res));
                });
            }
            NetCmd::UpdateUserFlag {
                base,
                token,
                key,
                enabled,
                value,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.update_user_flag(&base, &token, &key, enabled, value).await;
                    dispatch(&handle, &apply, NetEvent::FlagUpdated(res));
                });
            }
            NetCmd::Load2faStatus { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.get_2fa_status(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::TwoFactorStatusLoaded(res));
                });
            }
            NetCmd::TotpSetup { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.totp_setup(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::TotpSetupReady(res));
                });
            }
            NetCmd::TotpConfirm { base, token, code } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.totp_confirm(&base, &token, &code).await.map(|_| ());
                    dispatch(&handle, &apply, NetEvent::TwoFactorActionDone(res));
                });
            }
            NetCmd::Set2faPin { base, token, pin } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.set_2fa_pin(&base, &token, &pin).await.map(|_| ());
                    dispatch(&handle, &apply, NetEvent::TwoFactorActionDone(res));
                });
            }
            NetCmd::RegenerateBackupCodes { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.regenerate_backup_codes(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::BackupCodesGenerated(res));
                });
            }
            NetCmd::SetDeviceApproval {
                base,
                token,
                enabled,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.set_device_approval(&base, &token, enabled).await.map(|_| ());
                    dispatch(&handle, &apply, NetEvent::TwoFactorActionDone(res));
                });
            }
            NetCmd::Disable2faMethod {
                base,
                token,
                method,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.disable_2fa_method(&base, &token, &method).await.map(|_| ());
                    dispatch(&handle, &apply, NetEvent::TwoFactorActionDone(res));
                });
            }
            NetCmd::UpdateProfile {
                base,
                token,
                name,
                bio,
                status,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api
                        .update_me(
                            &base,
                            &token,
                            name.as_deref(),
                            bio.as_deref(),
                            status.as_deref(),
                        )
                        .await;
                    dispatch(&handle, &apply, NetEvent::ProfileUpdated(res));
                });
            }
            NetCmd::Logout { base, token } => {
                if let Some(task) = ws_task.take() {
                    task.abort();
                }
                ws_out_tx = None;
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let _ = api.logout(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::WsStatus(ConnectionState::Offline));
                    dispatch(&handle, &apply, NetEvent::LoggedOut);
                });
            }
            NetCmd::LoadChats { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.list_chats(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::ChatsLoaded(res));
                });
            }
            NetCmd::LoadMessages {
                base,
                token,
                chat_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.list_messages(&base, &token, &chat_id, 50).await;
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::MessagesLoaded {
                            chat_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::SendMessage {
                base,
                token,
                chat_id,
                body,
                client_tag,
                reply_to_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api
                        .send_message(
                            &base,
                            &token,
                            &chat_id,
                            &body,
                            Some(client_tag),
                            reply_to_id.as_deref(),
                        )
                        .await;
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::MessageSent {
                            chat_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::EditMessage {
                base,
                token,
                chat_id,
                message_id,
                body,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.edit_message(&base, &token, &message_id, &body).await;
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::MessageEdited {
                            chat_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::DeleteMessage {
                base,
                token,
                chat_id,
                message_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.delete_message(&base, &token, &message_id).await;
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::MessageDeleted {
                            chat_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::ToggleReaction {
                base,
                token,
                chat_id,
                message_id,
                emoji,
                remove,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let _ = if remove {
                        api.remove_reaction(&base, &token, &message_id, &emoji).await
                    } else {
                        api.add_reaction(&base, &token, &message_id, &emoji).await
                    };
                    if let Ok(msgs) = api.list_messages(&base, &token, &chat_id, 50).await {
                        dispatch(
                            &handle,
                            &apply,
                            NetEvent::MessagesLoaded {
                                chat_id,
                                result: Ok(msgs),
                            },
                        );
                    }
                });
            }
            NetCmd::SearchMessages { base, token, query } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.search_messages(&base, &token, &query).await;
                    dispatch(&handle, &apply, NetEvent::MessagesSearched(res));
                });
            }
            NetCmd::SetChatMuted {
                base,
                token,
                chat_id,
                muted,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api
                        .set_chat_muted(&base, &token, &chat_id, muted)
                        .await
                        .map(|_| ());
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::ChatMuted {
                            chat_id,
                            muted,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::ClearChatHistory {
                base,
                token,
                chat_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api
                        .clear_chat_history(&base, &token, &chat_id)
                        .await
                        .map(|_| ());
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::ChatHistoryCleared {
                            chat_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::CreateGroup {
                base,
                token,
                name,
                member_ids,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.create_group(&base, &token, &name, &member_ids).await;
                    dispatch(&handle, &apply, NetEvent::GroupCreated(res));
                });
            }
            NetCmd::LoadFolders { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.list_folders(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::FoldersLoaded(res));
                });
            }
            NetCmd::LoadSessions { base, token } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.list_sessions(&base, &token).await;
                    dispatch(&handle, &apply, NetEvent::SessionsLoaded(res));
                });
            }
            NetCmd::RevokeSession {
                base,
                token,
                session_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api
                        .revoke_session(&base, &token, &session_id)
                        .await
                        .map(|_| ());
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::SessionRevoked {
                            session_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::BlockUser {
                base,
                token,
                user_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.block_user(&base, &token, &user_id).await.map(|_| ());
                    dispatch(
                        &handle,
                        &apply,
                        NetEvent::UserBlocked {
                            user_id,
                            result: res,
                        },
                    );
                });
            }
            NetCmd::MarkRead {
                base,
                token,
                chat_id,
                message_id,
            } => {
                let api = api.clone();
                tokio::spawn(async move {
                    let _ = api
                        .mark_read(&base, &token, &chat_id, message_id.as_deref())
                        .await;
                });
            }
            NetCmd::SearchUsers { base, token, query } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.search_users(&base, &token, &query).await;
                    dispatch(&handle, &apply, NetEvent::UsersFound(res));
                });
            }
            NetCmd::CreateDm {
                base,
                token,
                user_id,
            } => {
                let api = api.clone();
                let handle = handle.clone();
                let apply = apply.clone();
                tokio::spawn(async move {
                    let res = api.create_dm(&base, &token, &user_id).await;
                    dispatch(&handle, &apply, NetEvent::DmCreated(res));
                });
            }
            NetCmd::ConnectWs { ws_url, token } => {
                if let Some(task) = ws_task.take() {
                    task.abort();
                }
                let (out_tx, out_rx) = mpsc::unbounded_channel();
                ws_out_tx = Some(out_tx);
                let handle = handle.clone();
                let apply = apply.clone();
                ws_task = Some(tokio::spawn(ws_supervisor(
                    ws_url, token, out_rx, handle, apply,
                )));
            }
            NetCmd::DisconnectWs => {
                if let Some(task) = ws_task.take() {
                    task.abort();
                }
                ws_out_tx = None;
                dispatch(&handle, &apply, NetEvent::WsStatus(ConnectionState::Offline));
            }
            NetCmd::SendWs(msg) => {
                if let Some(out) = &ws_out_tx {
                    let _ = out.send(msg);
                }
            }
        }
    }
}

async fn ws_supervisor<S, F>(
    ws_url: String,
    token: String,
    mut out_rx: UnboundedReceiver<ClientWsMsg>,
    handle: AppHandle<S>,
    apply: F,
) where
    S: 'static,
    F: Fn(&mut S, NetEvent) + Send + Sync + Clone + 'static,
{
    let mut attempt: u32 = 0;

    loop {
        let state = if attempt == 0 {
            ConnectionState::Connecting
        } else {
            ConnectionState::Reconnecting
        };
        dispatch(&handle, &apply, NetEvent::WsStatus(state));

        match tokio_tungstenite::connect_async(&ws_url).await {
            Ok((stream, _)) => {
                let (mut sink, mut source) = stream.split();
                let auth_frame = serde_json::to_string(&ClientWsMsg::Auth {
                    token: token.clone(),
                })
                .unwrap_or_default();
                if sink.send(WsMessage::Text(auth_frame.into())).await.is_err() {
                    attempt = attempt.saturating_add(1);
                } else {
                    let mut ping_interval = tokio::time::interval(Duration::from_secs(25));
                    ping_interval.tick().await; // consume immediate tick

                    loop {
                        tokio::select! {
                            incoming = source.next() => {
                                match incoming {
                                    Some(Ok(WsMessage::Text(txt))) => {
                                        if let Ok(ev) = serde_json::from_str::<ServerWsEvent>(&txt) {
                                            if matches!(ev, ServerWsEvent::Ready { .. }) {
                                                attempt = 0;
                                                dispatch(&handle, &apply, NetEvent::WsStatus(ConnectionState::Online));
                                            }
                                            dispatch(&handle, &apply, NetEvent::WsEvent(ev));
                                        }
                                    }
                                    Some(Ok(WsMessage::Ping(payload))) => {
                                        let _ = sink.send(WsMessage::Pong(payload)).await;
                                    }
                                    Some(Ok(WsMessage::Close(_))) | None => break,
                                    Some(Err(_)) => break,
                                    _ => {}
                                }
                            }
                            outgoing = out_rx.recv() => {
                                match outgoing {
                                    Some(msg) => {
                                        if let Ok(json) = serde_json::to_string(&msg) {
                                            if sink.send(WsMessage::Text(json.into())).await.is_err() {
                                                break;
                                            }
                                        }
                                    }
                                    None => return,
                                }
                            }
                            _ = ping_interval.tick() => {
                                if let Ok(json) = serde_json::to_string(&ClientWsMsg::Ping) {
                                    if sink.send(WsMessage::Text(json.into())).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(_) => {}
        }

        let backoff_secs = (1u64 << attempt.min(5)).min(30);
        attempt = attempt.saturating_add(1);
        dispatch(&handle, &apply, NetEvent::WsStatus(ConnectionState::Reconnecting));
        tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
    }
}
