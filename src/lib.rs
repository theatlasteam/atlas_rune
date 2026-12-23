#![forbid(unsafe_code)]

mod api;
mod config;
mod i18n;
mod net;
mod screens;
mod state;
mod theme;

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use api::{AuthResponse, MessageDto, ServerWsEvent};
use i18n::t;
use net::{NetClient, NetCmd, NetEvent};
use rune::{App, AppSpec, Cx, El, ImageCache, Spring, col, el, icon, row, text};
use rune_kit::{Divider, Kit, Sidebar, SidebarRow};
use screens::chat::{chat_pane, chat_sidebar};
use screens::new_chat::{new_chat_view, new_group_view};
use screens::onboarding::onboarding_view;
use screens::profile::profile_view;
use screens::settings::{
    appearance_view, secret_menu_view, security_2fa_view, server_config_dialog, settings_view,
    setup_backup_codes_view, setup_device_approval_view, setup_pin_view, setup_totp_view,
    theme_editor_view,
};
use state::{OnboardingStep, Screen, State};
use theme::{APPBAR_H, CHATS_BUBBLE_A, CHATS_BUBBLE_B, SETTINGS_ICON, USER_ICON, atlas_kit};

const LOGO_SVG: &[u8] = include_bytes!("../assets/atlas-logo.svg");

fn chat_pattern_svg(stroke: &str) -> Vec<u8> {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600" viewBox="0 0 800 600" fill="none">
  <defs>
    <pattern id="atlas-grid" width="48" height="48" patternUnits="userSpaceOnUse">
      <circle cx="4" cy="4" r="1.2" fill="{stroke}" fill-opacity="0.09"/>
      <circle cx="28" cy="28" r="1.2" fill="{stroke}" fill-opacity="0.09"/>
      <path d="M24 0 L24 6 M21 3 L27 3" stroke="{stroke}" stroke-opacity="0.06" stroke-width="1"/>
      <path d="M0 24 L6 24 M3 21 L3 27" stroke="{stroke}" stroke-opacity="0.06" stroke-width="1"/>
      <path d="M0 48 L48 0" stroke="{stroke}" stroke-opacity="0.025" stroke-width="1"/>
    </pattern>
  </defs>
  <rect width="800" height="600" fill="url(#atlas-grid)"/>
  <circle cx="660" cy="120" r="180" stroke="{stroke}" stroke-opacity="0.04" stroke-width="1"/>
  <circle cx="660" cy="120" r="120" stroke="{stroke}" stroke-opacity="0.035" stroke-width="1"/>
  <circle cx="140" cy="480" r="150" stroke="{stroke}" stroke-opacity="0.04" stroke-width="1"/>
</svg>"##
    )
    .into_bytes()
}

fn push_unique_message(
    map: &mut HashMap<String, Vec<MessageDto>>,
    chat_id: &str,
    msg: MessageDto,
) {
    let list = map.entry(chat_id.to_string()).or_default();
    if let Some(existing) = list.iter_mut().find(|m| m.id == msg.id) {
        *existing = msg;
    } else {
        list.push(msg);
    }
}

fn update_chat_preview(s: &mut State, chat_id: &str, msg: &MessageDto, bump_unread: bool) {
    if let Some(pos) = s.chats.iter().position(|c| c.id == chat_id) {
        let mut chat = s.chats.remove(pos);
        chat.last_message = Some(msg.clone());
        if bump_unread {
            chat.unread_count += 1;
        }
        s.chats.insert(0, chat);
    }
}

fn apply_net_event(s: &mut State, ev: NetEvent) {
    match ev {
        NetEvent::SessionRestored(Ok(user)) => {
            s.auth_busy = false;
            s.auth_error = None;
            s.current_user = Some(user);
            s.sync_profile_inputs();
            s.screen = Screen::Chat;
            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                net.send(NetCmd::ConnectWs {
                    ws_url: s.config.ws_url(),
                    token: tok.to_string(),
                });
                net.send(NetCmd::LoadChats {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
                net.send(NetCmd::LoadFolders {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
                net.send(NetCmd::LoadSessions {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
                net.send(NetCmd::LoadFlags {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
                net.send(NetCmd::Load2faStatus {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
            }
        }
        NetEvent::SessionRestored(Err(_)) => {
            s.auth_busy = false;
            s.config.set_auth_token(None);
        }
        NetEvent::HandleChecked { handle: _, result } => {
            s.auth_busy = false;
            match result {
                Ok(exists) => {
                    s.auth_error = None;
                    s.onboarding_step = if exists {
                        OnboardingStep::SignIn
                    } else {
                        OnboardingStep::CreateProfile
                    };
                }
                Err(err) => {
                    s.auth_error = Some(err.message);
                }
            }
        }
        NetEvent::AuthResult(Ok(AuthResponse { token, user })) => {
            s.auth_busy = false;
            s.auth_error = None;
            s.config.set_auth_token(Some(token.clone()));
            s.current_user = Some(user);
            s.sync_profile_inputs();
            s.screen = Screen::Chat;
            if let Some(net) = &s.net {
                net.send(NetCmd::ConnectWs {
                    ws_url: s.config.ws_url(),
                    token: token.clone(),
                });
                net.send(NetCmd::LoadChats {
                    base: s.config.api_base(),
                    token: token.clone(),
                });
                net.send(NetCmd::LoadFolders {
                    base: s.config.api_base(),
                    token: token.clone(),
                });
                net.send(NetCmd::LoadSessions {
                    base: s.config.api_base(),
                    token: token.clone(),
                });
                net.send(NetCmd::LoadFlags {
                    base: s.config.api_base(),
                    token: token.clone(),
                });
                net.send(NetCmd::Load2faStatus {
                    base: s.config.api_base(),
                    token,
                });
            }
        }
        NetEvent::AuthResult(Err(err)) => {
            s.auth_busy = false;
            s.auth_error = Some(err.message);
        }
        NetEvent::LoginRequires2fa {
            challenge_token,
            methods,
        } => {
            s.auth_busy = false;
            s.auth_error = None;
            s.two_fa_challenge_token = Some(challenge_token);
            s.two_fa_selected_method = methods
                .first()
                .cloned()
                .unwrap_or_else(|| "totp".to_string());
            s.two_fa_methods = methods;
            s.two_fa_code_input = rune::TextEdit::new("");
            s.onboarding_step = OnboardingStep::Verify2fa;
        }
        NetEvent::FlagsLoaded(Ok(flags)) => {
            s.feature_flags = flags;
        }
        NetEvent::FlagsLoaded(Err(_)) => {}
        NetEvent::FlagUpdated(Ok(updated)) => {
            if let Some(slot) = s.feature_flags.iter_mut().find(|f| f.key == updated.key) {
                *slot = updated;
            } else {
                s.feature_flags.push(updated);
            }
        }
        NetEvent::FlagUpdated(Err(err)) => {
            s.two_fa_message = Some(err.message);
        }
        NetEvent::TwoFactorStatusLoaded(Ok(st)) => {
            s.two_fa_status = Some(st);
        }
        NetEvent::TwoFactorStatusLoaded(Err(_)) => {}
        NetEvent::TotpSetupReady(Ok(setup)) => {
            s.totp_setup = Some(setup);
            s.two_fa_message = Some("Scan or copy the secret into your authenticator app, then enter the 6-digit code.".into());
        }
        NetEvent::TotpSetupReady(Err(err)) => {
            s.two_fa_message = Some(err.message);
        }
        NetEvent::TwoFactorActionDone(Ok(())) => {
            s.two_fa_message = Some("2FA settings updated.".into());
            s.totp_setup = None;
            s.totp_confirm_input = rune::TextEdit::new("");
            s.pin_input = rune::TextEdit::new("");
            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                net.send(NetCmd::Load2faStatus {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
            }
        }
        NetEvent::TwoFactorActionDone(Err(err)) => {
            s.two_fa_message = Some(err.message);
        }
        NetEvent::BackupCodesGenerated(Ok(dto)) => {
            s.backup_codes = dto.codes;
            s.two_fa_message = Some("Save these backup codes somewhere safe — each can be used once.".into());
            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                net.send(NetCmd::Load2faStatus {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                });
            }
        }
        NetEvent::BackupCodesGenerated(Err(err)) => {
            s.two_fa_message = Some(err.message);
        }
        NetEvent::ProfileUpdated(Ok(user)) => {
            s.profile_saving = false;
            s.current_user = Some(user);
            s.sync_profile_inputs();
            s.profile_feedback = Some((false, t(s.lang, "profile.saved").to_string()));
        }
        NetEvent::ProfileUpdated(Err(err)) => {
            s.profile_saving = false;
            s.profile_feedback = Some((true, err.message));
        }
        NetEvent::LoggedOut => {
            s.config.set_auth_token(None);
            s.current_user = None;
            s.chats.clear();
            s.active_chat_id = None;
            s.messages_by_chat.clear();
            s.user_search_results.clear();
            s.onboarding_step = OnboardingStep::Welcome;
            s.screen = Screen::Onboarding;
        }
        NetEvent::ChatsLoaded(Ok(chats)) => {
            if let Some(cache) = &s.logo_cache {
                let base = s.config.api_base();
                for chat in &chats {
                    if let Some(uid) = &chat.peer_user_id {
                        if !s.avatar_cache.contains_key(uid) {
                            let img = cache.url(&format!("{base}/api/users/{uid}/avatar"), 40.0, 2.0);
                            s.avatar_cache.insert(uid.clone(), img);
                        }
                    }
                }
            }
            s.chats = chats;
            if s.active_chat_id.is_none() {
                if let Some(first) = s.chats.first() {
                    let cid = first.id.clone();
                    s.active_chat_id = Some(cid.clone());
                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                        net.send(NetCmd::LoadMessages {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            chat_id: cid,
                        });
                    }
                }
            }
        }
        NetEvent::MessagesLoaded {
            chat_id,
            result: Ok(msgs),
        } => {
            s.messages_by_chat.insert(chat_id, msgs);
        }
        NetEvent::MessageSent {
            chat_id,
            result: Ok(msg),
        } => {
            update_chat_preview(s, &chat_id, &msg, false);
            push_unique_message(&mut s.messages_by_chat, &chat_id, msg);
        }
        NetEvent::MessageEdited {
            chat_id,
            result: Ok(msg),
        }
        | NetEvent::MessageDeleted {
            chat_id,
            result: Ok(msg),
        } => {
            push_unique_message(&mut s.messages_by_chat, &chat_id, msg.clone());
            if let Some(chat) = s.chats.iter_mut().find(|c| c.id == chat_id) {
                if chat.last_message.as_ref().map(|m| m.id.as_str()) == Some(msg.id.as_str()) {
                    chat.last_message = Some(msg);
                }
            }
        }
        NetEvent::MessagesSearched(Ok(msgs)) => {
            s.msg_search_results = msgs;
        }
        NetEvent::ChatMuted {
            chat_id,
            muted,
            result: Ok(()),
        } => {
            if let Some(chat) = s.chats.iter_mut().find(|c| c.id == chat_id) {
                chat.muted = muted;
            }
        }
        NetEvent::ChatHistoryCleared {
            chat_id,
            result: Ok(()),
        } => {
            s.messages_by_chat.remove(&chat_id);
            if let Some(chat) = s.chats.iter_mut().find(|c| c.id == chat_id) {
                chat.last_message = None;
                chat.unread_count = 0;
            }
        }
        NetEvent::FoldersLoaded(Ok(folders)) => {
            s.folders = folders;
        }
        NetEvent::SessionsLoaded(Ok(sessions)) => {
            s.sessions = sessions;
        }
        NetEvent::SessionRevoked {
            session_id,
            result: Ok(()),
        } => {
            s.sessions.retain(|sess| sess.id != session_id);
        }
        NetEvent::UsersFound(Ok(users)) => {
            s.user_search_results = users;
        }
        NetEvent::DmCreated(Ok(chat)) | NetEvent::GroupCreated(Ok(chat)) => {
            let cid = chat.id.clone();
            if !s.chats.iter().any(|c| c.id == cid) {
                s.chats.insert(0, chat);
            }
            s.user_search_results.clear();
            s.group_selected_members.clear();
            s.group_name = rune::TextEdit::new("");
            s.active_chat_id = Some(cid.clone());
            s.screen = Screen::Chat;
            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                net.send(NetCmd::LoadMessages {
                    base: s.config.api_base(),
                    token: tok.to_string(),
                    chat_id: cid,
                });
            }
        }
        NetEvent::WsStatus(status) => {
            s.ws_status = status;
        }
        NetEvent::WsEvent(ev) => match ev {
            ServerWsEvent::Message { message } | ServerWsEvent::MessageAck { message, .. } => {
                let cid = message.chat_id.clone();
                let mid = message.id.clone();
                let is_me = s
                    .current_user
                    .as_ref()
                    .map(|u| u.id == message.author_id)
                    .unwrap_or(false);
                let is_active = s.active_chat_id.as_deref() == Some(cid.as_str());
                s.typing_by_chat.remove(&cid);
                update_chat_preview(s, &cid, &message, !is_me && !is_active);
                push_unique_message(&mut s.messages_by_chat, &cid, message);
                if is_active && !is_me {
                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                        net.send(NetCmd::MarkRead {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            chat_id: cid,
                            message_id: Some(mid),
                        });
                    }
                }
            }
            ServerWsEvent::MessageUpdated { message } => {
                let cid = message.chat_id.clone();
                push_unique_message(&mut s.messages_by_chat, &cid, message.clone());
                if let Some(chat) = s.chats.iter_mut().find(|c| c.id == cid) {
                    if chat.last_message.as_ref().map(|m| m.id.as_str()) == Some(message.id.as_str()) {
                        chat.last_message = Some(message);
                    }
                }
            }
            ServerWsEvent::Presence { user_id, online } => {
                for chat in &mut s.chats {
                    if chat.peer_user_id.as_deref() == Some(user_id.as_str()) {
                        chat.online = online;
                    }
                }
            }
            ServerWsEvent::Typing { chat_id, user_id, .. } => {
                let is_me = s
                    .current_user
                    .as_ref()
                    .map(|u| u.id == user_id)
                    .unwrap_or(false);
                if !is_me {
                    s.typing_by_chat.insert(chat_id, user_id);
                }
            }
            ServerWsEvent::Read { chat_id, user_id, .. } => {
                if s.current_user.as_ref().map(|u| u.id == user_id).unwrap_or(false) {
                    if let Some(chat) = s.chats.iter_mut().find(|c| c.id == chat_id) {
                        chat.unread_count = 0;
                    }
                }
            }
            ServerWsEvent::ChatCreated { chat } => {
                if !s.chats.iter().any(|c| c.id == chat.id) {
                    s.chats.insert(0, chat);
                }
            }
            ServerWsEvent::ChatCleared { chat_id } => {
                s.messages_by_chat.remove(&chat_id);
                if let Some(chat) = s.chats.iter_mut().find(|c| c.id == chat_id) {
                    chat.last_message = None;
                    chat.unread_count = 0;
                }
            }
            _ => {}
        },
        _ => {}
    }
}

fn trigger_nav_chats(s: &mut State) {
    s.screen = Screen::Chat;
    s.nav_chats_kicking = true;
    s.nav_chats_gen = s.nav_chats_gen.wrapping_add(1);
    let gen = s.nav_chats_gen;
    if let Some(handle) = s.app_handle.clone() {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(170));
            handle.update(move |s, _| {
                if s.nav_chats_gen == gen {
                    s.nav_chats_kicking = false;
                }
            });
        });
    }
}

fn trigger_nav_profile(s: &mut State) {
    s.screen = Screen::Profile;
    s.nav_profile_kicking = true;
    s.nav_profile_gen = s.nav_profile_gen.wrapping_add(1);
    let gen = s.nav_profile_gen;
    if let Some(handle) = s.app_handle.clone() {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(170));
            handle.update(move |s, _| {
                if s.nav_profile_gen == gen {
                    s.nav_profile_kicking = false;
                }
            });
        });
    }
}

fn trigger_nav_settings(s: &mut State) {
    s.settings_return = Screen::Chat;
    s.screen = Screen::Settings;
    s.nav_settings_spins = s.nav_settings_spins.wrapping_add(1);
}

fn mobile_bottom_nav(s: &State, kit: &Kit) -> El {
    let lang = s.lang;
    let chats_active = s.screen == Screen::Chat;
    let profile_active = s.screen == Screen::Profile;
    let settings_active = s.screen == Screen::Settings;

    let chats_color = if chats_active { kit.c.border_focus } else { kit.c.text_muted };
    let profile_color = if profile_active { kit.c.border_focus } else { kit.c.text_muted };
    let settings_color = if settings_active { kit.c.border_focus } else { kit.c.text_muted };

    let bubble_spring_a = Spring::new(0.45, 0.4);
    let bubble_spring_b = Spring::new(0.5, 0.4);
    let chats_icon = el()
        .key("nav-icon-chats")
        .size(24.0, 24.0)
        .child(
            el().key("nav-icon-chats-b")
                .size(24.0, 24.0)
                .center()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .offset(
                    if s.nav_chats_kicking { 2.0 } else { 0.0 },
                    if s.nav_chats_kicking { -1.5 } else { 0.0 },
                )
                .rotate(if s.nav_chats_kicking { 0.18 } else { 0.0 })
                .offset_motion(bubble_spring_b)
                .rotate_motion(bubble_spring_b)
                .child(icon(&CHATS_BUBBLE_B, 22.0).color(chats_color)),
        )
        .child(
            el().key("nav-icon-chats-a")
                .size(24.0, 24.0)
                .center()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .offset(
                    if s.nav_chats_kicking { -2.0 } else { 0.0 },
                    if s.nav_chats_kicking { 1.5 } else { 0.0 },
                )
                .rotate(if s.nav_chats_kicking { -0.18 } else { 0.0 })
                .offset_motion(bubble_spring_a)
                .rotate_motion(bubble_spring_a)
                .child(icon(&CHATS_BUBBLE_A, 22.0).color(chats_color)),
        );

    let profile_spring = Spring::new(0.42, 0.42);
    let profile_icon = el()
        .key("nav-icon-profile")
        .size(24.0, 24.0)
        .center()
        .offset(0.0, if s.nav_profile_kicking { -3.5 } else { 0.0 })
        .scale(if s.nav_profile_kicking { 1.12 } else { 1.0 })
        .offset_motion(profile_spring)
        .scale_motion(profile_spring)
        .child(icon(&USER_ICON, 22.0).color(profile_color));

    let settings_icon = el()
        .key("nav-icon-settings")
        .size(24.0, 24.0)
        .center()
        .rotate(s.nav_settings_spins as f32 * PI)
        .rotate_motion(Spring::new(0.7, 0.25))
        .child(icon(&SETTINGS_ICON, 22.0).color(settings_color));

    let nav_btn = |key: &'static str, label: &'static str, glyph: El, color: rune::Color, on_press: fn(&mut State)| {
        kit.interactive(
            col()
                .key(key)
                .grow(1.0)
                .h(58.0)
                .center()
                .gap(3.0)
                .role("button")
                .label(label)
                .focusable(true)
                .token_motion(kit.motion.overlay)
                .on_press(on_press)
                .child(glyph)
                .child(text(label).font(kit.ty.caption()).color(color)),
        )
    };

    let nav_row = row()
        .w_full()
        .child(nav_btn(
            "nav-chats",
            t(lang, "nav.chats"),
            chats_icon,
            chats_color,
            trigger_nav_chats,
        ))
        .child(nav_btn(
            "nav-profile",
            t(lang, "nav.profile"),
            profile_icon,
            profile_color,
            trigger_nav_profile,
        ))
        .child(nav_btn(
            "nav-settings",
            t(lang, "nav.settings"),
            settings_icon,
            settings_color,
            trigger_nav_settings,
        ));

    col()
        .w_full()
        .fill(kit.c.layer_01)
        .child(Divider::horizontal().build(kit))
        .child(nav_row)
}

fn desktop_nav_rail(s: &State, kit: &Kit) -> El {
    let lang = s.lang;
    let active_idx = match s.screen {
        Screen::Profile => 1,
        Screen::Settings
        | Screen::Appearance
        | Screen::SecretMenu
        | Screen::Security2fa
        | Screen::SetupTotp
        | Screen::SetupPin
        | Screen::SetupBackupCodes
        | Screen::SetupDeviceApproval
        | Screen::ThemeEditor => 2,
        _ => 0,
    };

    let chats_active = active_idx == 0;
    let profile_active = active_idx == 1;
    let settings_active = active_idx == 2;
    let chats_color = if chats_active { kit.c.border_focus } else { kit.c.text_muted };
    let profile_color = if profile_active { kit.c.border_focus } else { kit.c.text_muted };
    let settings_color = if settings_active { kit.c.border_focus } else { kit.c.text_muted };

    let bubble_spring_a = Spring::new(0.45, 0.4);
    let bubble_spring_b = Spring::new(0.5, 0.4);
    let chats_icon = el()
        .key("rail-icon-chats")
        .size(24.0, 24.0)
        .child(
            el().key("rail-icon-chats-b")
                .size(24.0, 24.0)
                .center()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .offset(
                    if s.nav_chats_kicking { 2.0 } else { 0.0 },
                    if s.nav_chats_kicking { -1.5 } else { 0.0 },
                )
                .rotate(if s.nav_chats_kicking { 0.18 } else { 0.0 })
                .offset_motion(bubble_spring_b)
                .rotate_motion(bubble_spring_b)
                .child(icon(&CHATS_BUBBLE_B, 22.0).color(chats_color)),
        )
        .child(
            el().key("rail-icon-chats-a")
                .size(24.0, 24.0)
                .center()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .offset(
                    if s.nav_chats_kicking { -2.0 } else { 0.0 },
                    if s.nav_chats_kicking { 1.5 } else { 0.0 },
                )
                .rotate(if s.nav_chats_kicking { -0.18 } else { 0.0 })
                .offset_motion(bubble_spring_a)
                .rotate_motion(bubble_spring_a)
                .child(icon(&CHATS_BUBBLE_A, 22.0).color(chats_color)),
        );

    let profile_spring = Spring::new(0.42, 0.42);
    let profile_icon = el()
        .key("rail-icon-profile")
        .size(24.0, 24.0)
        .center()
        .offset(0.0, if s.nav_profile_kicking { -3.5 } else { 0.0 })
        .scale(if s.nav_profile_kicking { 1.12 } else { 1.0 })
        .offset_motion(profile_spring)
        .scale_motion(profile_spring)
        .child(icon(&USER_ICON, 22.0).color(profile_color));

    let settings_icon = el()
        .key("rail-icon-settings")
        .size(24.0, 24.0)
        .center()
        .rotate(s.nav_settings_spins as f32 * PI)
        .rotate_motion(Spring::new(0.7, 0.25))
        .child(icon(&SETTINGS_ICON, 22.0).color(settings_color));

    let sidebar = Sidebar::new()
        .label("Navigation")
        .row_height(40.0)
        .row_gap(4.0)
        .child(
            SidebarRow::new(t(lang, "nav.chats"))
                .avatar(chats_icon)
                .selected(chats_active)
                .on_select(|s: &mut State, _tx| trigger_nav_chats(s))
                .build(kit)
                .key("rail-chats"),
        )
        .child(
            SidebarRow::new(t(lang, "nav.profile"))
                .avatar(profile_icon)
                .selected(profile_active)
                .on_select(|s: &mut State, _tx| trigger_nav_profile(s))
                .build(kit)
                .key("rail-profile"),
        )
        .child(
            SidebarRow::new(t(lang, "nav.settings"))
                .avatar(settings_icon)
                .selected(settings_active)
                .on_select(|s: &mut State, _tx| trigger_nav_settings(s))
                .build(kit)
                .key("rail-settings"),
        )
        .build(kit);

    let brand_header = row()
        .w_full()
        .h(APPBAR_H)
        .px(14.0)
        .gap(10.0)
        .items_center()
        .child(if let Some(im) = &s.logo_image {
            el().size(24.0, 24.0).pixels(im.pixels())
        } else {
            el().size(24.0, 24.0)
                .radius(4.0)
                .fill(kit.c.border_focus.alpha(0.22))
        })
        .child(
            text("Atlas")
                .font(rune::tok::type_::TITLE)
                .color(kit.c.text_base),
        );

    let (u_name, u_handle, u_id) = s
        .current_user
        .as_ref()
        .map(|u| (u.name.as_str(), u.handle.as_str(), Some(u.id.as_str())))
        .unwrap_or(("Atlas User", "atlas", None));
    let user_footer = kit.interactive(
        row()
            .key("rail-user-footer")
            .w_full()
            .px(10.0)
            .py(10.0)
            .gap(8.0)
            .items_center()
            .radius(kit.radius.md)
            .focusable(true)
            .on_press(trigger_nav_profile)
            .child(screens::chat::avatar_circle(
                u_name,
                s.ws_status == net::ConnectionState::Online,
                28.0,
                kit,
                u_id.and_then(|id| s.avatar_cache.get(id)),
            ))
            .child(
                col()
                    .grow(1.0)
                    .gap(1.0)
                    .child(text(u_name).font(rune::tok::type_::BODY).color(kit.c.text_base))
                    .child(
                        text(format!("@{u_handle}"))
                            .font(kit.ty.caption())
                            .color(kit.c.text_muted),
                    ),
            ),
    );

    row()
        .h_full()
        .child(
            col()
                .w(168.0)
                .h_full()
                .fill(kit.c.layer_01)
                .child(brand_header)
                .child(Divider::horizontal().build(kit))
                .child(el().w_full().grow(1.0).child(sidebar))
                .child(Divider::horizontal().build(kit))
                .child(el().w_full().padding(6.0).child(user_footer)),
        )
        .child(Divider::vertical().build(kit))
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let custom = if s.custom_theme_enabled {
        Some(&s.custom_theme)
    } else {
        None
    };
    let kit = atlas_kit(s.dark, s.accent, custom);
    let mut overlays = Vec::new();
    let show_shell = s.current_user.is_some()
        && matches!(s.screen, Screen::Chat | Screen::Profile | Screen::Settings);

    let content = if show_shell {
        let main_area = match s.screen {
            Screen::Chat => {
                if s.bigger_touch {
                    if s.active_chat_id.is_some() {
                        chat_pane(s, &kit)
                    } else {
                        chat_sidebar(s, &kit, &mut overlays)
                    }
                } else {
                    row()
                        .w_full()
                        .h_full()
                        .child(chat_sidebar(s, &kit, &mut overlays))
                        .child(chat_pane(s, &kit))
                }
            }
            Screen::Profile => profile_view(s, &kit),
            Screen::Settings => settings_view(s, &kit, &mut overlays),
            _ => el().w_full().h_full(),
        };

        if s.bigger_touch {
            if s.screen == Screen::Chat && s.active_chat_id.is_some() {
                main_area
            } else {
                col()
                    .key("app-shell-mobile")
                    .w_full()
                    .h_full()
                    .fill(kit.c.page)
                    .child(el().grow(1.0).w_full().child(main_area))
                    .child(mobile_bottom_nav(s, &kit))
            }
        } else {
            row()
                .key("app-shell-desktop")
                .w_full()
                .h_full()
                .fill(kit.c.page)
                .child(desktop_nav_rail(s, &kit))
                .child(el().grow(1.0).h_full().child(main_area))
        }
    } else {
        match s.screen {
            Screen::Onboarding => onboarding_view(s, &kit, &mut overlays),
            Screen::Chat => row()
                .w_full()
                .h_full()
                .fill(kit.c.page)
                .child(chat_sidebar(s, &kit, &mut overlays))
                .child(chat_pane(s, &kit)),
            Screen::NewChat => new_chat_view(s, &kit),
            Screen::NewGroup => new_group_view(s, &kit),
            Screen::Profile => profile_view(s, &kit),
            Screen::Settings => settings_view(s, &kit, &mut overlays),
            Screen::Appearance => appearance_view(s, &kit),
            Screen::SecretMenu => secret_menu_view(s, &kit),
            Screen::Security2fa => security_2fa_view(s, &kit),
            Screen::SetupTotp => setup_totp_view(s, &kit),
            Screen::SetupPin => setup_pin_view(s, &kit),
            Screen::SetupBackupCodes => setup_backup_codes_view(s, &kit),
            Screen::SetupDeviceApproval => setup_device_approval_view(s, &kit),
            Screen::ThemeEditor => theme_editor_view(s, &kit),
        }
    };

    server_config_dialog(s, &kit, &mut overlays);

    el().w_full().h_full().child(content).children(overlays)
}

pub fn run_app() {
    let app = App::new(AppSpec::<State> {
        scenes: &[
            ("chat", |s| s.screen = Screen::Chat),
            ("light", |s| s.dark = false),
            ("theme-editor", |s| {
                s.dev_mode = true;
                s.screen = Screen::ThemeEditor;
                if let Some(gen) = theme::CustomTheme::generate_from_seed("#06B6D4", true) {
                    s.custom_theme = gen;
                    s.custom_theme_enabled = true;
                }
                s.sync_theme_inputs();
            }),
        ],
        fonts: &[include_bytes!("../assets/fonts/Manrope.ttf")],
        families: ("Manrope", "ui-monospace"),
        ..AppSpec::new("Atlas — Rune", (720.0, 520.0), State::default, view)
    });
    let handle = app.handle();
    let net = NetClient::spawn(handle.clone(), apply_net_event);

    let handle_for_state = handle.clone();
    handle.update(move |s, _tx| {
        let cache = ImageCache::new(Arc::new(|| {}));
        s.logo_image = Some(cache.svg(LOGO_SVG.to_vec(), 64.0, 2.0));
        s.chat_bg_dark = Some(cache.svg(chat_pattern_svg("#F6F2EA"), 800.0, 1.0));
        s.chat_bg_light = Some(cache.svg(chat_pattern_svg("#181410"), 800.0, 1.0));
        s.logo_cache = Some(cache);
        s.net = Some(net.clone());
        s.app_handle = Some(handle_for_state);

        if let Some(tok) = s.config.auth_token().map(str::to_string) {
            s.auth_busy = true;
            net.send(NetCmd::RestoreSession {
                base: s.config.api_base(),
                token: tok,
            });
        }
    });

    app.run();
}

rune::android_main!(run_app);

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn tapping_logo_seven_times_opens_server_dialog() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(State::default(), view, (720.0, 520.0), env);
        rt.frame(0.0);
        assert_eq!(rt.state.seed_words.len(), 12);
        assert!(rt.state.screen == Screen::Onboarding);
        assert!(!rt.state.server_dialog_open);

        let (lx, ly) = rt.find("atlas-logo").unwrap();
        for _ in 0..7 {
            rt.pointer_down(lx, ly);
            rt.pointer_up(lx, ly);
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.server_dialog_open);
    }
}
