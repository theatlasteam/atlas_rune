use std::f32::consts::FRAC_PI_4;
use std::time::Instant;

use rune::tok::type_;
use rune::{Color, El, ScrollSpec, Spring, TextEdit, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Divider, IconButton, IconButtonVariant, Kit, TextField,
};

use crate::api::ClientWsMsg;
use crate::i18n::t;
use crate::net::NetCmd;
use crate::state::{Screen, State};
use crate::theme::{
    APPBAR_H, BACK_ICON, CHATS_ICON, PLUS_ICON, SEND_ICON, USERS_GROUP_ICON, ink_on_accent,
};

pub fn avatar_circle(
    initial: &str,
    online: bool,
    size: f32,
    kit: &Kit,
    img: Option<&rune::Image>,
) -> El {
    let ch = initial
        .chars()
        .next()
        .unwrap_or('A')
        .to_uppercase()
        .to_string();
    let circle = if let Some(im) = img {
        el().size(size, size).radius(size * 0.5).pixels(im.pixels())
    } else {
        el().size(size, size)
            .radius(size * 0.5)
            .fill(kit.c.border_focus.alpha(0.22))
            .border(1.0, kit.c.border_focus.alpha(0.4))
            .center()
            .child(text(ch).font(type_::BODY).color(kit.c.text_base))
    };
    if online {
        el().size(size, size)
            .child(circle)
            .child(
                el().size(10.0, 10.0)
                    .radius(5.0)
                    .fill(kit.c.border_focus)
                    .border(1.5, kit.c.page)
                    .pin(None, None, Some(0.0), Some(0.0)),
            )
    } else {
        circle
    }
}

fn format_short_time(sent_at: &str) -> Option<String> {
    // Extract HH:MM from ISO-8601 timestamps like "2026-11-30T09:15:00Z"
    let t_part = sent_at.split('T').nth(1)?;
    if t_part.len() >= 5 {
        Some(t_part[..5].to_string())
    } else {
        None
    }
}

pub fn chat_sidebar(s: &State, kit: &Kit, overlays: &mut Vec<El>) -> El {
    let mut list = col().gap(4.0).w_full().grow(1.0).scroll(ScrollSpec {
        stick_bottom: false,
    });

    if s.chats.is_empty() {
        list = list.child(
            col()
                .w_full()
                .px(12.0)
                .py(28.0)
                .items_center()
                .gap(6.0)
                .child(icon(&CHATS_ICON, 22.0).color(kit.c.text_muted))
                .child(
                    text(t(s.lang, "chat.noMessages"))
                        .font(kit.ty.caption())
                        .color(kit.c.text_muted),
                ),
        );
    }

    for chat in &s.chats {
        if let Some(ref fid) = s.active_folder_id {
            if let Some(folder) = s.folders.iter().find(|f| &f.id == fid) {
                if !folder.chat_ids.iter().any(|id| id == &chat.id) {
                    continue;
                }
            }
        }
        let cid = chat.id.clone();
        let last_msg_id = chat.last_message.as_ref().map(|m| m.id.clone());
        let selected = s.active_chat_id.as_deref() == Some(cid.as_str());
        let bg = if selected {
            kit.c.layer_02
        } else {
            Color::TRANSPARENT
        };
        let border_col = if selected {
            kit.c.border_base
        } else {
            Color::TRANSPARENT
        };
        let preview = if s.typing_by_chat.contains_key(&cid) {
            "typing..."
        } else {
            chat.last_message
                .as_ref()
                .map(|m| {
                    if m.deleted {
                        "Message deleted"
                    } else {
                        m.body.as_str()
                    }
                })
                .unwrap_or(t(s.lang, "chat.noMessages"))
        };
        let item = row()
            .w_full()
            .px(10.0)
            .py(if s.bigger_touch { 11.0 } else { 8.0 })
            .gap(10.0)
            .items_center()
            .radius(kit.radius.md)
            .fill(bg)
            .border(1.0, border_col)
            .focusable(true)
            .on_press(move |s: &mut State| {
                s.active_chat_id = Some(cid.clone());
                s.reply_to_message = None;
                s.editing_message_id = None;
                s.selected_message_id = None;
                s.chat_menu_open = false;
                if let Some(c) = s.chats.iter_mut().find(|c| c.id == cid) {
                    c.unread_count = 0;
                }
                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                    net.send(NetCmd::LoadMessages {
                        base: s.config.api_base(),
                        token: tok.to_string(),
                        chat_id: cid.clone(),
                    });
                    net.send(NetCmd::MarkRead {
                        base: s.config.api_base(),
                        token: tok.to_string(),
                        chat_id: cid.clone(),
                        message_id: last_msg_id.clone(),
                    });
                    net.send(NetCmd::SendWs(ClientWsMsg::Focus {
                        chat_id: Some(cid.clone()),
                    }));
                }
            })
            .child(avatar_circle(
                &chat.name,
                chat.online,
                38.0,
                kit,
                chat.peer_user_id
                    .as_deref()
                    .and_then(|uid| s.avatar_cache.get(uid)),
            ))
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(text(&chat.name).font(type_::BODY).color(kit.c.text_base))
                            .child(if chat.unread_count > 0 {
                                Badge::new(chat.unread_count.to_string())
                                    .variant(BadgeVariant::Accent)
                                    .build(kit)
                            } else {
                                el().size(0.0, 0.0)
                            }),
                    )
                    .child(text(preview).font(kit.ty.caption()).color(kit.c.text_muted)),
            );
        list = list.child(kit.interactive(item));
    }
    list = list.child(el().h(84.0));

    let mut sidebar = col()
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(
            row()
                .w_full()
                .h(APPBAR_H)
                .px(16.0)
                .justify_between()
                .items_center()
                .fill(kit.c.layer_01)
                .child(text(t(s.lang, "nav.chats")).font(type_::TITLE).color(kit.c.text_base)),
        )
        .child(Divider::horizontal().build(kit));

    if !s.folders.is_empty() {
        let mut tabs = row().w_full().px(8.0).py(6.0).gap(6.0);
        let all_active = s.active_folder_id.is_none();
        tabs = tabs.child(kit.interactive(
            el().px(10.0)
                .py(4.0)
                .radius(kit.radius.md)
                .fill(if all_active {
                    kit.c.border_focus.alpha(0.2)
                } else {
                    kit.c.layer_01
                })
                .focusable(true)
                .on_press(|s: &mut State| s.active_folder_id = None)
                .child(text("All").font(kit.ty.caption()).color(kit.c.text_base)),
        ));
        for folder in &s.folders {
            let fid = folder.id.clone();
            let active = s.active_folder_id.as_deref() == Some(fid.as_str());
            tabs = tabs.child(kit.interactive(
                el().px(10.0)
                    .py(4.0)
                    .radius(kit.radius.md)
                    .fill(if active {
                        kit.c.border_focus.alpha(0.2)
                    } else {
                        kit.c.layer_01
                    })
                    .focusable(true)
                    .on_press(move |s: &mut State| s.active_folder_id = Some(fid.clone()))
                    .child(text(&folder.name).font(kit.ty.caption()).color(kit.c.text_base)),
            ));
        }
        sidebar = sidebar.child(tabs).child(Divider::horizontal().build(kit));
    }

    let sidebar = sidebar.child(col().w_full().grow(1.0).padding(8.0).child(list));

    let fab_size = if s.bigger_touch { 48.0 } else { 42.0 };
    let top = kit.c.border_focus;
    let bottom = Color::p3(top.r * 0.72, top.g * 0.72, top.b * 0.72);
    let fab_spring = Spring::new(0.42, 0.52);

    let fab_icon = el()
        .key("chat-fab-plus")
        .size(20.0, 20.0)
        .center()
        .rotate(if s.fab_menu_open { FRAC_PI_4 } else { 0.0 })
        .rotate_motion(fab_spring)
        .child(icon(&PLUS_ICON, 20.0).color(ink_on_accent()));

    let fab_trigger = kit.interactive(
        el().key("chat-fab")
            .size(fab_size, fab_size)
            .radius(kit.radius.md)
            .gradient(top, bottom)
            .border(1.0, top.alpha(0.55))
            .center()
            .role("button")
            .label(t(s.lang, "newChat.title"))
            .focusable(true)
            .on_press(|s: &mut State| s.fab_menu_open = !s.fab_menu_open)
            .child(fab_icon),
    );

    let mut fab_stack = col().items_end().gap(8.0);
    if s.fab_menu_open {
        let menu_row = |key: &'static str,
                        glyph: &'static rune::Icon,
                        label: &'static str,
                        on_press: fn(&mut State)| {
            kit.interactive(
                row()
                    .key(key)
                    .w(168.0)
                    .h(if s.bigger_touch { 44.0 } else { 38.0 })
                    .px(12.0)
                    .gap(10.0)
                    .items_center()
                    .radius(kit.radius.sm)
                    .role("button")
                    .label(label)
                    .focusable(true)
                    .on_press(on_press)
                    .child(icon(glyph, 16.0).color(kit.c.text_muted))
                    .child(text(label).font(type_::BODY).color(kit.c.text_base)),
            )
        };

        let menu_card = col()
            .key("chat-fab-menu-items")
            .padding(4.0)
            .gap(2.0)
            .radius(kit.radius.md)
            .fill(kit.c.layer_01)
            .border(1.0, kit.c.border_base)
            .child(menu_row(
                "fab-new-chat",
                &CHATS_ICON,
                t(s.lang, "newChat.title"),
                |s: &mut State| {
                    s.fab_menu_open = false;
                    s.user_search_results.clear();
                    s.screen = Screen::NewChat;
                },
            ))
            .child(Divider::horizontal().build(kit))
            .child(menu_row(
                "fab-new-group",
                &USERS_GROUP_ICON,
                t(s.lang, "newGroup.title"),
                |s: &mut State| {
                    s.fab_menu_open = false;
                    s.user_search_results.clear();
                    s.screen = Screen::NewGroup;
                },
            ));

        fab_stack = fab_stack.child(menu_card);
    }
    fab_stack = fab_stack.child(fab_trigger);

    let _ = overlays;
    let mut container = el().w_full().h_full().child(sidebar);
    if s.fab_menu_open {
        container = container.child(
            el().key("chat-fab-scrim")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(Color::BLACK.alpha(0.18))
                .on_press(|s: &mut State| s.fab_menu_open = false),
        );
    }
    container = container.child(el().pin(None, None, Some(16.0), Some(16.0)).child(fab_stack));

    if s.bigger_touch {
        container
    } else {
        row()
            .h_full()
            .child(el().w(272.0).h_full().child(container))
            .child(Divider::vertical().build(kit))
    }
}

pub fn chat_pane(s: &State, kit: &Kit) -> El {
    let Some(active_id) = s.active_chat_id.as_ref() else {
        return el().grow(1.0).h_full().center().child(
            col()
                .items_center()
                .gap(12.0)
                .child(
                    el().size(64.0, 64.0)
                        .radius(32.0)
                        .fill(kit.c.border_focus.alpha(0.14))
                        .center()
                        .child(icon(&CHATS_ICON, 26.0).color(kit.c.border_focus)),
                )
                .child(
                    text(t(s.lang, "chat.emptyTitle"))
                        .font(type_::TITLE)
                        .color(kit.c.text_base),
                )
                .child(
                    text(t(s.lang, "chat.emptySubtitle"))
                        .font(kit.ty.caption())
                        .color(kit.c.text_muted),
                ),
        );
    };

    let chat = s.chats.iter().find(|c| &c.id == active_id);
    let chat_name = chat.map(|c| c.name.as_str()).unwrap_or("Chat");
    let chat_online = chat.map(|c| c.online).unwrap_or(false);
    let chat_muted = chat.map(|c| c.muted).unwrap_or(false);
    let peer_user_id = chat.and_then(|c| c.peer_user_id.clone());
    let is_typing = s.typing_by_chat.contains_key(active_id);
    let my_id = s.current_user.as_ref().map(|u| u.id.as_str()).unwrap_or("");
    let msgs = s
        .messages_by_chat
        .get(active_id)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let mut feed = col()
        .w_full()
        .h_full()
        .padding(16.0)
        .gap(8.0)
        .scroll(ScrollSpec { stick_bottom: true });
    for msg in msgs {
        let is_me = msg.author_id == my_id;
        let is_selected = s.selected_message_id.as_deref() == Some(msg.id.as_str());
        let top = kit.c.border_focus;
        let bottom = Color::p3(top.r * 0.72, top.g * 0.72, top.b * 0.72);
        let ts = format_short_time(&msg.sent_at);

        let mut inner = col().gap(4.0);
        if let Some(ref reply) = msg.reply_to {
            let reply_snippet = if reply.body.len() > 64 {
                format!("{}...", &reply.body[..64])
            } else {
                reply.body.clone()
            };
            inner = inner.child(
                el().px(8.0)
                    .py(4.0)
                    .radius(kit.radius.sm)
                    .fill(if is_me {
                        Color::BLACK.alpha(0.18)
                    } else {
                        kit.c.page.alpha(0.6)
                    })
                    .child(
                        text(reply_snippet)
                            .font(kit.ty.caption())
                            .color(if is_me {
                                ink_on_accent().alpha(0.85)
                            } else {
                                kit.c.text_muted
                            })
                            .wrap(),
                    ),
            );
        }

        let body_text = if msg.deleted {
            "Message deleted"
        } else if msg.sealed {
            "Sealed time capsule"
        } else {
            msg.body.as_str()
        };
        inner = inner.child(
            text(body_text)
                .font(type_::BODY)
                .color(if msg.deleted {
                    if is_me {
                        ink_on_accent().alpha(0.6)
                    } else {
                        kit.c.text_muted
                    }
                } else if is_me {
                    ink_on_accent()
                } else {
                    kit.c.text_base
                })
                .wrap(),
        );

        let mut meta_parts = Vec::new();
        if msg.edited_at.is_some() && !msg.deleted {
            meta_parts.push("edited".to_string());
        }
        if let Some(time_str) = ts {
            meta_parts.push(time_str);
        }
        if !meta_parts.is_empty() {
            inner = inner.child(
                row().w_full().justify_end().child(
                    text(meta_parts.join(" · "))
                        .font(kit.ty.caption())
                        .color(if is_me {
                            ink_on_accent().alpha(0.68)
                        } else {
                            kit.c.text_muted
                        }),
                ),
            );
        }

        let mid_select = msg.id.clone();
        let bubble = if is_me {
            el().max_w(400.0)
                .px(12.0)
                .py(8.0)
                .radius(kit.radius.lg)
                .gradient(top, bottom)
                .focusable(true)
                .on_press(move |s: &mut State| {
                    if s.selected_message_id.as_deref() == Some(mid_select.as_str()) {
                        s.selected_message_id = None;
                    } else {
                        s.selected_message_id = Some(mid_select.clone());
                    }
                })
                .child(inner)
        } else {
            el().max_w(400.0)
                .px(12.0)
                .py(8.0)
                .radius(kit.radius.lg)
                .fill(kit.c.layer_02)
                .border(1.0, kit.c.border_base)
                .focusable(true)
                .on_press(move |s: &mut State| {
                    if s.selected_message_id.as_deref() == Some(mid_select.as_str()) {
                        s.selected_message_id = None;
                    } else {
                        s.selected_message_id = Some(mid_select.clone());
                    }
                })
                .child(inner)
        };

        let mut msg_col = col().gap(4.0).child(bubble);
        if is_me {
            msg_col = msg_col.items_end();
        } else {
            msg_col = msg_col.items_start();
        }

        if !msg.reactions.is_empty() {
            let mut react_row = row().gap(4.0);
            for r in &msg.reactions {
                let reacted = r.user_ids.iter().any(|u| u == my_id);
                let cid_r = active_id.clone();
                let mid_r = msg.id.clone();
                let emoji_r = r.emoji.clone();
                let label = format!("{} {}", r.emoji, r.user_ids.len());
                react_row = react_row.child(kit.interactive(
                    el().px(8.0)
                        .py(2.0)
                        .radius(kit.radius.md)
                        .fill(if reacted {
                            kit.c.border_focus.alpha(0.24)
                        } else {
                            kit.c.layer_01
                        })
                        .border(
                            1.0,
                            if reacted {
                                kit.c.border_focus
                            } else {
                                kit.c.border_base
                            },
                        )
                        .focusable(true)
                        .on_press(move |s: &mut State| {
                            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                net.send(NetCmd::ToggleReaction {
                                    base: s.config.api_base(),
                                    token: tok.to_string(),
                                    chat_id: cid_r.clone(),
                                    message_id: mid_r.clone(),
                                    emoji: emoji_r.clone(),
                                    remove: reacted,
                                });
                            }
                        })
                        .child(text(label).font(kit.ty.caption()).color(kit.c.text_base)),
                ));
            }
            msg_col = msg_col.child(react_row);
        }

        if is_selected && !msg.deleted {
            let mut actions = row()
                .gap(6.0)
                .px(8.0)
                .py(4.0)
                .radius(kit.radius.md)
                .fill(kit.c.layer_01)
                .border(1.0, kit.c.border_base);

            let reply_msg = msg.clone();
            actions = actions.child(kit.interactive(
                el().px(6.0)
                    .py(2.0)
                    .radius(kit.radius.sm)
                    .focusable(true)
                    .on_press(move |s: &mut State| {
                        s.reply_to_message = Some(reply_msg.clone());
                        s.editing_message_id = None;
                        s.selected_message_id = None;
                    })
                    .child(text("Reply").font(kit.ty.caption()).color(kit.c.text_base)),
            ));

            for quick_emoji in ["👍", "❤️", "😂"] {
                let cid_q = active_id.clone();
                let mid_q = msg.id.clone();
                let already = msg
                    .reactions
                    .iter()
                    .any(|r| r.emoji == quick_emoji && r.user_ids.iter().any(|u| u == my_id));
                actions = actions.child(kit.interactive(
                    el().px(5.0)
                        .py(2.0)
                        .radius(kit.radius.sm)
                        .focusable(true)
                        .on_press(move |s: &mut State| {
                            s.selected_message_id = None;
                            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                net.send(NetCmd::ToggleReaction {
                                    base: s.config.api_base(),
                                    token: tok.to_string(),
                                    chat_id: cid_q.clone(),
                                    message_id: mid_q.clone(),
                                    emoji: quick_emoji.to_string(),
                                    remove: already,
                                });
                            }
                        })
                        .child(text(quick_emoji).font(kit.ty.caption()).color(kit.c.text_base)),
                ));
            }

            if is_me {
                let edit_id = msg.id.clone();
                let edit_body = msg.body.clone();
                actions = actions.child(kit.interactive(
                    el().px(6.0)
                        .py(2.0)
                        .radius(kit.radius.sm)
                        .focusable(true)
                        .on_press(move |s: &mut State| {
                            s.editing_message_id = Some(edit_id.clone());
                            s.reply_to_message = None;
                            s.message_draft = TextEdit::new(&edit_body);
                            s.selected_message_id = None;
                        })
                        .child(text("Edit").font(kit.ty.caption()).color(kit.c.text_base)),
                ));

                let del_cid = active_id.clone();
                let del_mid = msg.id.clone();
                actions = actions.child(kit.interactive(
                    el().px(6.0)
                        .py(2.0)
                        .radius(kit.radius.sm)
                        .focusable(true)
                        .on_press(move |s: &mut State| {
                            s.selected_message_id = None;
                            if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                net.send(NetCmd::DeleteMessage {
                                    base: s.config.api_base(),
                                    token: tok.to_string(),
                                    chat_id: del_cid.clone(),
                                    message_id: del_mid.clone(),
                                });
                            }
                        })
                        .child(text("Delete").font(kit.ty.caption()).color(kit.c.danger.fg)),
                ));
            }
            msg_col = msg_col.child(actions);
        }

        let r = row().w_full();
        let r = if is_me {
            r.justify_end()
        } else {
            r.justify_start()
        };
        feed = feed.child(r.child(msg_col));
    }

    let mut header_left = row().gap(10.0).items_center();

    if s.bigger_touch {
        header_left = header_left.child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(s.lang, "common.back"))
                .on_press(|s: &mut State| s.active_chat_id = None)
                .build(kit)
                .key("mobile-chat-back"),
        );
    }

    let subtitle_text = if is_typing {
        "typing..."
    } else if chat_muted {
        "Muted"
    } else if chat_online {
        t(s.lang, "chat.online")
    } else {
        s.ws_status.label()
    };

    header_left = header_left
        .child(avatar_circle(
            chat_name,
            chat_online,
            34.0,
            kit,
            chat.and_then(|c| c.peer_user_id.as_deref())
                .and_then(|uid| s.avatar_cache.get(uid)),
        ))
        .child(
            col()
                .gap(1.0)
                .child(text(chat_name).font(type_::BODY).color(kit.c.text_base))
                .child(
                    text(subtitle_text)
                        .font(kit.ty.caption())
                        .color(if is_typing || chat_online {
                            kit.c.border_focus
                        } else {
                            kit.c.text_muted
                        }),
                ),
        );

    let header_actions = row()
        .gap(6.0)
        .items_center()
        .child(kit.interactive(
            el().px(8.0)
                .py(4.0)
                .radius(kit.radius.sm)
                .focusable(true)
                .on_press(|s: &mut State| {
                    s.msg_search_open = !s.msg_search_open;
                    if !s.msg_search_open {
                        s.msg_search_results.clear();
                    }
                })
                .child(text("Search").font(kit.ty.caption()).color(kit.c.text_muted)),
        ))
        .child(kit.interactive(
            el().px(8.0)
                .py(4.0)
                .radius(kit.radius.sm)
                .focusable(true)
                .on_press(|s: &mut State| s.chat_menu_open = !s.chat_menu_open)
                .child(text("More").font(kit.ty.caption()).color(kit.c.text_muted)),
        ));

    let header = row()
        .w_full()
        .h(56.0)
        .px(16.0)
        .justify_between()
        .items_center()
        .fill(kit.c.layer_01)
        .child(header_left)
        .child(header_actions);

    let send_cid = active_id.clone();
    let top = kit.c.border_focus;
    let bottom = Color::p3(top.r * 0.72, top.g * 0.72, top.b * 0.72);
    let send_btn = kit.interactive(
        el().key("send-btn")
            .size(36.0, 36.0)
            .radius(18.0)
            .gradient(top, bottom)
            .center()
            .role("button")
            .label(t(s.lang, "chat.send"))
            .focusable(true)
            .on_press(move |s: &mut State| {
                let body = s.message_draft.text.trim().to_string();
                if body.is_empty() {
                    return;
                }
                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                    if let Some(edit_id) = s.editing_message_id.take() {
                        net.send(NetCmd::EditMessage {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            chat_id: send_cid.clone(),
                            message_id: edit_id,
                            body,
                        });
                    } else {
                        let reply_to_id = s.reply_to_message.take().map(|m| m.id);
                        let tag = format!("rune-{}", Instant::now().elapsed().as_nanos());
                        net.send(NetCmd::SendMessage {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            chat_id: send_cid.clone(),
                            body,
                            client_tag: tag,
                            reply_to_id,
                        });
                    }
                    s.message_draft = TextEdit::new("");
                }
            })
            .child(icon(&SEND_ICON, 16.0).color(ink_on_accent())),
    );

    let chat_bg_img = if s.dark {
        s.chat_bg_dark.as_ref()
    } else {
        s.chat_bg_light.as_ref()
    };

    let mut feed_container = el()
        .w_full()
        .grow(1.0)
        .gradient(kit.c.page, kit.c.border_focus.alpha(0.05));
    if let Some(bg) = chat_bg_img {
        feed_container = feed_container.child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .pixels(bg.pixels()),
        );
    }
    feed_container = feed_container.child(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .child(feed),
    );

    if s.chat_menu_open {
        let mute_cid = active_id.clone();
        let clear_cid = active_id.clone();
        let mut menu = col()
            .padding(6.0)
            .gap(4.0)
            .radius(kit.radius.md)
            .fill(kit.c.layer_01)
            .border(1.0, kit.c.border_base)
            .child(kit.interactive(
                el().px(10.0)
                    .py(6.0)
                    .radius(kit.radius.sm)
                    .focusable(true)
                    .on_press(move |s: &mut State| {
                        s.chat_menu_open = false;
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(NetCmd::SetChatMuted {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                                chat_id: mute_cid.clone(),
                                muted: !chat_muted,
                            });
                        }
                    })
                    .child(
                        text(if chat_muted { "Unmute chat" } else { "Mute chat" })
                            .font(kit.ty.caption())
                            .color(kit.c.text_base),
                    ),
            ))
            .child(kit.interactive(
                el().px(10.0)
                    .py(6.0)
                    .radius(kit.radius.sm)
                    .focusable(true)
                    .on_press(move |s: &mut State| {
                        s.chat_menu_open = false;
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(NetCmd::ClearChatHistory {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                                chat_id: clear_cid.clone(),
                            });
                        }
                    })
                    .child(text("Clear history").font(kit.ty.caption()).color(kit.c.danger.fg)),
            ));

        if let Some(pid) = peer_user_id {
            menu = menu.child(kit.interactive(
                el().px(10.0)
                    .py(6.0)
                    .radius(kit.radius.sm)
                    .focusable(true)
                    .on_press(move |s: &mut State| {
                        s.chat_menu_open = false;
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(NetCmd::BlockUser {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                                user_id: pid.clone(),
                            });
                        }
                    })
                    .child(text("Block user").font(kit.ty.caption()).color(kit.c.danger.fg)),
            ));
        }

        feed_container = feed_container.child(
            el().pin(Some(8.0), None, None, Some(12.0)).child(menu),
        );
    }

    let mut root = col()
        .grow(1.0)
        .h_full()
        .child(header)
        .child(Divider::horizontal().build(kit));

    if s.msg_search_open {
        let mut search_bar = col()
            .w_full()
            .px(14.0)
            .py(8.0)
            .gap(6.0)
            .fill(kit.c.layer_01)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .child(
                        el().grow(1.0).child(
                            TextField::new("Search messages...", &s.msg_search_input)
                                .hide_label()
                                .on_edit(|s: &mut State| &mut s.msg_search_input)
                                .build(kit)
                                .key("msg-search-input"),
                        ),
                    )
                    .child(kit.interactive(
                        el().px(10.0)
                            .py(6.0)
                            .radius(kit.radius.sm)
                            .fill(kit.c.layer_02)
                            .focusable(true)
                            .on_press(|s: &mut State| {
                                let q = s.msg_search_input.text.trim().to_string();
                                if !q.is_empty() {
                                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                        net.send(NetCmd::SearchMessages {
                                            base: s.config.api_base(),
                                            token: tok.to_string(),
                                            query: q,
                                        });
                                    }
                                }
                            })
                            .child(text("Find").font(kit.ty.caption()).color(kit.c.text_base)),
                    )),
            );
        for res in s.msg_search_results.iter().take(5) {
            search_bar = search_bar.child(
                text(&res.body)
                    .font(kit.ty.caption())
                    .color(kit.c.text_muted),
            );
        }
        root = root
            .child(search_bar)
            .child(Divider::horizontal().build(kit));
    }

    root = root
        .child(feed_container)
        .child(Divider::horizontal().build(kit));

    if s.editing_message_id.is_some() || s.reply_to_message.is_some() {
        let banner_label = if s.editing_message_id.is_some() {
            "Editing message".to_string()
        } else if let Some(ref r) = s.reply_to_message {
            let preview = if r.body.len() > 48 {
                format!("{}...", &r.body[..48])
            } else {
                r.body.clone()
            };
            format!("Replying to: {preview}")
        } else {
            String::new()
        };
        root = root
            .child(
                row()
                    .w_full()
                    .px(14.0)
                    .py(6.0)
                    .justify_between()
                    .items_center()
                    .fill(kit.c.layer_02)
                    .child(
                        text(banner_label)
                            .font(kit.ty.caption())
                            .color(kit.c.border_focus),
                    )
                    .child(kit.interactive(
                        el().px(6.0)
                            .py(2.0)
                            .radius(kit.radius.sm)
                            .focusable(true)
                            .on_press(|s: &mut State| {
                                s.editing_message_id = None;
                                s.reply_to_message = None;
                                s.message_draft = TextEdit::new("");
                            })
                            .child(text("Cancel").font(kit.ty.caption()).color(kit.c.text_muted)),
                    )),
            )
            .child(Divider::horizontal().build(kit));
    }

    root.child(
        row()
            .w_full()
            .px(14.0)
            .py(10.0)
            .gap(8.0)
            .items_center()
            .fill(kit.c.layer_01)
            .child(
                el().grow(1.0).child(
                    TextField::new(t(s.lang, "chat.messagePlaceholder"), &s.message_draft)
                        .hide_label()
                        .on_edit(|s: &mut State| &mut s.message_draft)
                        .build(kit)
                        .key("draft-input"),
                ),
            )
            .child(send_btn),
    )
}
