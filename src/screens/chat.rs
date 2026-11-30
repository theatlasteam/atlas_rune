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
        let cid = chat.id.clone();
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
        let preview = chat
            .last_message
            .as_ref()
            .map(|m| m.body.as_str())
            .unwrap_or(t(s.lang, "chat.noMessages"));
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
                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                    net.send(NetCmd::LoadMessages {
                        base: s.config.api_base(),
                        token: tok.to_string(),
                        chat_id: cid.clone(),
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

    let sidebar = col()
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
        .child(Divider::horizontal().build(kit))
        .child(col().w_full().grow(1.0).padding(8.0).child(list));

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
        let top = kit.c.border_focus;
        let bottom = Color::p3(top.r * 0.72, top.g * 0.72, top.b * 0.72);
        let ts = format_short_time(&msg.sent_at);
        let mut inner = col().gap(3.0).child(
            text(&msg.body)
                .font(type_::BODY)
                .color(if is_me { ink_on_accent() } else { kit.c.text_base })
                .wrap(),
        );
        if let Some(time_str) = ts {
            inner = inner.child(
                row().w_full().justify_end().child(
                    text(time_str)
                        .font(kit.ty.caption())
                        .color(if is_me {
                            ink_on_accent().alpha(0.68)
                        } else {
                            kit.c.text_muted
                        }),
                ),
            );
        }
        let bubble = if is_me {
            el().max_w(400.0)
                .px(12.0)
                .py(8.0)
                .radius(kit.radius.lg)
                .gradient(top, bottom)
                .child(inner)
        } else {
            el().max_w(400.0)
                .px(12.0)
                .py(8.0)
                .radius(kit.radius.lg)
                .fill(kit.c.layer_02)
                .border(1.0, kit.c.border_base)
                .child(inner)
        };
        let r = row().w_full();
        let r = if is_me {
            r.justify_end()
        } else {
            r.justify_start()
        };
        feed = feed.child(r.child(bubble));
    }

    let mut header = row()
        .w_full()
        .h(56.0)
        .px(16.0)
        .gap(10.0)
        .items_center()
        .fill(kit.c.layer_01);

    if s.bigger_touch {
        header = header.child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(s.lang, "common.back"))
                .on_press(|s: &mut State| s.active_chat_id = None)
                .build(kit)
                .key("mobile-chat-back"),
        );
    }

    header = header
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
                    text(if chat_online { t(s.lang, "chat.online") } else { s.ws_status.label() })
                        .font(kit.ty.caption())
                        .color(if chat_online {
                            kit.c.border_focus
                        } else {
                            kit.c.text_muted
                        }),
                ),
        );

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
                    let tag = format!("rune-{}", Instant::now().elapsed().as_nanos());
                    net.send(NetCmd::SendMessage {
                        base: s.config.api_base(),
                        token: tok.to_string(),
                        chat_id: send_cid.clone(),
                        body,
                        client_tag: tag,
                    });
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

    col()
        .grow(1.0)
        .h_full()
        .child(header)
        .child(Divider::horizontal().build(kit))
        .child(feed_container)
        .child(Divider::horizontal().build(kit))
        .child(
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
