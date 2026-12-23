use rune::tok::type_;
use rune::{El, ScrollSpec, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Divider, IconButton, IconButtonVariant, Kit, TextField, glyphs};

use crate::i18n::t;
use crate::net::NetCmd;
use crate::screens::chat::avatar_circle;
use crate::state::{Screen, State};
use crate::theme::{BACK_ICON, CHATS_ICON, USERS_GROUP_ICON, gradient_button};

fn run_user_search(s: &mut State) {
    let q = s.chat_search.text.trim().to_string();
    if q.is_empty() {
        s.user_search_results.clear();
    } else if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
        net.send(NetCmd::SearchUsers {
            base: s.config.api_base(),
            token: tok.to_string(),
            query: q,
        });
    }
}

pub fn new_chat_view(s: &State, kit: &Kit) -> El {
    let lang = s.lang;
    let appbar = row()
        .w_full()
        .h(if s.bigger_touch { 56.0 } else { 48.0 })
        .px(12.0)
        .gap(8.0)
        .items_center()
        .fill(kit.c.layer_01)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(lang, "common.back"))
                .on_press(|s: &mut State| {
                    s.user_search_results.clear();
                    s.screen = Screen::Chat;
                })
                .build(kit)
                .key("new-chat-back"),
        )
        .child(
            text(t(lang, "newChat.title"))
                .font(type_::TITLE)
                .color(kit.c.text_base),
        );

    let search_bar = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(
            el().grow(1.0).child(
                TextField::new(t(lang, "chat.searchPlaceholder"), &s.chat_search)
                    .hide_label()
                    .on_edit(|s: &mut State| &mut s.chat_search)
                    .build(kit)
                    .key("new-chat-search-input"),
            ),
        )
        .child(
            Button::new(t(lang, "common.search"))
                .variant(ButtonVariant::Outline)
                .on_press(run_user_search)
                .build(kit)
                .key("new-chat-search-btn"),
        );

    let results = if s.user_search_results.is_empty() {
        el().grow(1.0).w_full().center().child(
            col()
                .items_center()
                .gap(10.0)
                .child(
                    el().size(56.0, 56.0)
                        .radius(28.0)
                        .fill(kit.c.border_focus.alpha(0.14))
                        .center()
                        .child(icon(&CHATS_ICON, 24.0).color(kit.c.border_focus)),
                )
                .child(
                    text(t(lang, "newChat.empty"))
                        .font(kit.ty.caption())
                        .color(kit.c.text_muted),
                ),
        )
    } else {
        let mut list = col().gap(4.0).w_full().grow(1.0).scroll(ScrollSpec {
            stick_bottom: false,
        });
        for user in &s.user_search_results {
            let uid = user.id.clone();
            let display = if user.name.trim().is_empty() {
                format!("@{}", user.handle)
            } else {
                user.name.clone()
            };
            let sub = format!("@{}", user.handle);
            let item = row()
                .w_full()
                .px(12.0)
                .py(if s.bigger_touch { 12.0 } else { 8.0 })
                .gap(10.0)
                .items_center()
                .radius(kit.radius.md)
                .fill(kit.c.layer_01)
                .border(1.0, kit.c.border_base)
                .focusable(true)
                .on_press(move |s: &mut State| {
                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                        net.send(NetCmd::CreateDm {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            user_id: uid.clone(),
                        });
                    }
                    s.screen = Screen::Chat;
                })
                .child(avatar_circle(
                    &display,
                    false,
                    38.0,
                    kit,
                    s.avatar_cache.get(&user.id),
                ))
                .child(
                    col()
                        .gap(2.0)
                        .child(text(display).font(type_::BODY).color(kit.c.text_base))
                        .child(text(sub).font(kit.ty.caption()).color(kit.c.text_muted)),
                );
            list = list.child(kit.interactive(item));
        }
        list
    };

    col()
        .key("screen-new-chat")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .token_motion(kit.motion.overlay)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .padding(16.0)
                .gap(12.0)
                .child(search_bar)
                .child(results),
        )
}

pub fn new_group_view(s: &State, kit: &Kit) -> El {
    let lang = s.lang;
    let appbar = row()
        .w_full()
        .h(if s.bigger_touch { 56.0 } else { 48.0 })
        .px(12.0)
        .gap(8.0)
        .items_center()
        .fill(kit.c.layer_01)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(lang, "common.back"))
                .on_press(|s: &mut State| {
                    s.user_search_results.clear();
                    s.screen = Screen::Chat;
                })
                .build(kit)
                .key("new-group-back"),
        )
        .child(
            text(t(lang, "newGroup.title"))
                .font(type_::TITLE)
                .color(kit.c.text_base),
        );

    let mut selected_row = row().w_full().gap(6.0);
    for m in &s.group_selected_members {
        let mid = m.id.clone();
        let label = if m.name.trim().is_empty() {
            format!("@{} ×", m.handle)
        } else {
            format!("{} ×", m.name)
        };
        selected_row = selected_row.child(kit.interactive(
            el().px(10.0)
                .py(4.0)
                .radius(kit.radius.md)
                .fill(kit.c.border_focus.alpha(0.18))
                .border(1.0, kit.c.border_focus.alpha(0.45))
                .focusable(true)
                .on_press(move |s: &mut State| {
                    s.group_selected_members.retain(|u| u.id != mid);
                })
                .child(text(label).font(kit.ty.caption()).color(kit.c.text_base)),
        ));
    }

    let mut search_list = col().gap(4.0).w_full().max_h(180.0).scroll(ScrollSpec {
        stick_bottom: false,
    });
    for user in &s.user_search_results {
        let already = s.group_selected_members.iter().any(|u| u.id == user.id);
        let u_clone = user.clone();
        let display = if user.name.trim().is_empty() {
            format!("@{}", user.handle)
        } else {
            user.name.clone()
        };
        let sub = format!("@{}", user.handle);
        let item = row()
            .w_full()
            .px(10.0)
            .py(6.0)
            .gap(10.0)
            .items_center()
            .justify_between()
            .radius(kit.radius.md)
            .fill(if already {
                kit.c.border_focus.alpha(0.14)
            } else {
                kit.c.layer_01
            })
            .border(
                1.0,
                if already {
                    kit.c.border_focus
                } else {
                    kit.c.border_base
                },
            )
            .focusable(true)
            .on_press(move |s: &mut State| {
                if let Some(pos) = s
                    .group_selected_members
                    .iter()
                    .position(|u| u.id == u_clone.id)
                {
                    s.group_selected_members.remove(pos);
                } else {
                    s.group_selected_members.push(u_clone.clone());
                }
            })
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(avatar_circle(
                        &display,
                        false,
                        30.0,
                        kit,
                        s.avatar_cache.get(&user.id),
                    ))
                    .child(
                        col()
                            .gap(1.0)
                            .child(text(display).font(type_::BODY).color(kit.c.text_base))
                            .child(text(sub).font(kit.ty.caption()).color(kit.c.text_muted)),
                    ),
            )
            .child(
                text(if already { "Added" } else { "Add" })
                    .font(kit.ty.caption())
                    .color(if already {
                        kit.c.border_focus
                    } else {
                        kit.c.text_muted
                    }),
            );
        search_list = search_list.child(kit.interactive(item));
    }

    let mut body = col()
        .w_full()
        .max_w(440.0)
        .gap(14.0)
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(
                    el().size(44.0, 44.0)
                        .radius(22.0)
                        .fill(kit.c.border_focus.alpha(0.14))
                        .center()
                        .child(icon(&USERS_GROUP_ICON, 22.0).color(kit.c.border_focus)),
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text(t(lang, "newGroup.title"))
                                .font(type_::TITLE)
                                .color(kit.c.text_base),
                        )
                        .child(
                            text(t(lang, "newGroup.subtitle"))
                                .font(kit.ty.caption())
                                .color(kit.c.text_muted),
                        ),
                ),
        )
        .child(
            TextField::new(t(lang, "newGroup.namePlaceholder"), &s.group_name)
                .hide_label()
                .on_edit(|s: &mut State| &mut s.group_name)
                .build(kit)
                .key("new-group-name"),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    el().grow(1.0).child(
                        TextField::new(t(lang, "chat.searchPlaceholder"), &s.chat_search)
                            .hide_label()
                            .on_edit(|s: &mut State| &mut s.chat_search)
                            .build(kit)
                            .key("new-group-search"),
                    ),
                )
                .child(
                    IconButton::new(glyphs::DEFAULT.search)
                        .variant(IconButtonVariant::Ghost)
                        .label(t(lang, "common.search"))
                        .on_press(run_user_search)
                        .build(kit)
                        .key("new-group-search-btn"),
                ),
        );

    if !s.group_selected_members.is_empty() {
        body = body.child(selected_row);
    }
    if !s.user_search_results.is_empty() {
        body = body.child(search_list);
    }

    body = body.child(
        row().w_full().justify_end().child(gradient_button(
            kit,
            "new-group-create",
            t(lang, "newGroup.create"),
            |s: &mut State| {
                let name = s.group_name.text.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let member_ids: Vec<String> = s
                    .group_selected_members
                    .iter()
                    .map(|u| u.id.clone())
                    .collect();
                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                    net.send(NetCmd::CreateGroup {
                        base: s.config.api_base(),
                        token: tok.to_string(),
                        name,
                        member_ids,
                    });
                }
            },
        )),
    );

    col()
        .key("screen-new-group")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .token_motion(kit.motion.overlay)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(el().grow(1.0).w_full().padding(20.0).center().child(body))
}
