use rune::tok::type_;
use rune::{El, FileDialogOptions, ScrollSpec, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Divider, IconButton, IconButtonVariant, Kit,
    TextField, glyphs,
};

use crate::i18n::t;
use crate::net::{ConnectionState, NetCmd};
use crate::state::{Screen, State};
use crate::theme::{
    APPBAR_H, AT_ICON, AtlasList, AtlasListItem, BACK_ICON, CAMERA_ICON, CHATS_ICON, SERVER_ICON,
    gradient_button, ink_on_accent, status_pill,
};

pub fn profile_view(s: &State, kit: &Kit) -> El {
    let lang = s.lang;
    let show_back = s.current_user.is_none();
    let mut appbar = row()
        .w_full()
        .h(APPBAR_H)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .fill(kit.c.layer_01);

    let mut left_bar = row().items_center().gap(8.0);
    if show_back {
        left_bar = left_bar.child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(lang, "common.back"))
                .on_press(|s: &mut State| s.screen = Screen::Chat)
                .build(kit)
                .key("profile-back"),
        );
    }
    left_bar = left_bar.child(
        text(t(lang, "nav.profile"))
            .font(type_::TITLE)
            .color(kit.c.text_base),
    );
    appbar = appbar
        .child(left_bar)
        .child(status_pill(
            s.ws_status.label(),
            s.ws_status == ConnectionState::Online,
            kit,
        ));

    let (name, handle, bio, status_str, verified, uid) = s
        .current_user
        .as_ref()
        .map(|u| {
            (
                u.name.as_str(),
                u.handle.as_str(),
                u.bio.as_str(),
                u.status.as_str(),
                u.verified,
                Some(u.id.as_str()),
            )
        })
        .unwrap_or(("Atlas User", "atlas", "", "", false, None));

    let initial = name
        .chars()
        .next()
        .unwrap_or('A')
        .to_uppercase()
        .to_string();

    let has_custom_avatar = uid.and_then(|id| s.avatar_cache.get(id)).is_some();

    let avatar_base = if let Some(im) = uid.and_then(|id| s.avatar_cache.get(id)) {
        el().size(80.0, 80.0).radius(40.0).pixels(im.pixels())
    } else {
        el().size(80.0, 80.0)
            .radius(40.0)
            .fill(kit.c.border_focus.alpha(0.18))
            .border(1.5, kit.c.border_focus.alpha(0.45))
            .center()
            .child(
                text(initial)
                    .font(rune::TextStyle { size: 30.0, ..type_::TITLE }.lh(34.0))
                    .color(kit.c.text_base),
            )
    };

    let camera_chip = el()
        .size(26.0, 26.0)
        .radius(13.0)
        .fill(kit.c.border_focus)
        .border(2.0, kit.c.layer_01)
        .center()
        .pin(None, None, Some(0.0), Some(0.0))
        .child(icon(&CAMERA_ICON, 13.0).color(ink_on_accent()));

    let avatar_btn = kit.interactive(
        el().key("profile-avatar-btn")
            .size(80.0, 80.0)
            .radius(40.0)
            .role("button")
            .label(t(lang, "profile.changePhoto"))
            .focusable(true)
            .on_press_tx(|_s: &mut State, tx| {
                let opts = FileDialogOptions::default();
                tx.open_file(opts, |s: &mut State, res, _tx| {
                    if let Ok(Some(file)) = res {
                        if let (Some(cache), Some(uid)) = (
                            &s.logo_cache,
                            s.current_user.as_ref().map(|u| u.id.clone()),
                        ) {
                            let url = format!("file://{}", file.display());
                            let img = cache.url(&url, 80.0, 2.0);
                            s.avatar_cache.insert(uid, img);
                        }
                    }
                });
            })
            .child(avatar_base)
            .child(camera_chip),
    );

    let mut name_row = row().gap(8.0).items_center().child(
        text(name)
            .font(type_::TITLE)
            .color(kit.c.text_base),
    );
    if verified {
        name_row = name_row.child(
            Badge::new(t(lang, "profile.verified"))
                .variant(BadgeVariant::Accent)
                .build(kit),
        );
    }

    let mut identity_meta = col()
        .grow(1.0)
        .gap(4.0)
        .child(name_row)
        .child(
            text(format!("@{handle}"))
                .font(kit.ty.caption())
                .color(kit.c.text_muted),
        );

    if !status_str.is_empty() {
        identity_meta = identity_meta.child(
            text(status_str)
                .font(kit.ty.caption())
                .color(kit.c.border_focus),
        );
    }
    if !bio.is_empty() {
        identity_meta = identity_meta.child(
            text(bio)
                .font(type_::BODY)
                .color(kit.c.text_base)
                .wrap(),
        );
    }

    let mut photo_actions = row().gap(8.0).items_center().child(
        Button::new(t(lang, "profile.changePhoto"))
            .variant(ButtonVariant::Outline)
            .on_press_tx(|_s: &mut State, tx| {
                let opts = FileDialogOptions::default();
                tx.open_file(opts, |s: &mut State, res, _tx| {
                    if let Ok(Some(file)) = res {
                        if let (Some(cache), Some(uid)) = (
                            &s.logo_cache,
                            s.current_user.as_ref().map(|u| u.id.clone()),
                        ) {
                            let url = format!("file://{}", file.display());
                            let img = cache.url(&url, 80.0, 2.0);
                            s.avatar_cache.insert(uid, img);
                        }
                    }
                });
            })
            .build(kit)
            .key("profile-change-pfp"),
    );

    if has_custom_avatar {
        photo_actions = photo_actions.child(
            Button::new(t(lang, "profile.removePhoto"))
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut State| {
                    if let Some(uid) = s.current_user.as_ref().map(|u| u.id.clone()) {
                        s.avatar_cache.remove(&uid);
                    }
                })
                .build(kit)
                .key("profile-remove-pfp"),
        );
    }

    let hero_card = col()
        .w_full()
        .padding(16.0)
        .gap(14.0)
        .radius(kit.radius.md)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_center()
                .child(avatar_btn)
                .child(identity_meta),
        )
        .child(Divider::horizontal().build(kit))
        .child(photo_actions);

    // Editable profile details card
    let is_dirty = s.profile_name_input.text.trim() != name
        || s.profile_bio_input.text != bio
        || s.profile_status_input.text != status_str;

    let mut edit_card = col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .radius(kit.radius.md)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .child(
            TextField::new(t(lang, "profile.displayName"), &s.profile_name_input)
                .placeholder(name)
                .on_edit(|s: &mut State| &mut s.profile_name_input)
                .build(kit)
                .key("profile-name-input"),
        )
        .child(
            TextField::new(t(lang, "profile.status"), &s.profile_status_input)
                .placeholder(t(lang, "profile.statusPlaceholder"))
                .on_edit(|s: &mut State| &mut s.profile_status_input)
                .build(kit)
                .key("profile-status-input"),
        )
        .child(
            TextField::new(t(lang, "profile.bio"), &s.profile_bio_input)
                .placeholder(t(lang, "profile.bioPlaceholder"))
                .on_edit(|s: &mut State| &mut s.profile_bio_input)
                .build(kit)
                .key("profile-bio-input"),
        );

    if let Some((is_err, msg)) = &s.profile_feedback {
        edit_card = edit_card.child(
            text(msg)
                .font(kit.ty.caption())
                .color(if *is_err {
                    kit.c.danger.fg
                } else {
                    kit.c.border_focus
                }),
        );
    }

    let save_label = if s.profile_saving {
        t(lang, "profile.saving")
    } else {
        t(lang, "profile.save")
    };

    edit_card = edit_card.child(
        row()
            .w_full()
            .justify_between()
            .items_center()
            .gap(8.0)
            .child(
                Button::new(t(lang, "profile.reset"))
                    .variant(ButtonVariant::Outline)
                    .disabled(!is_dirty || s.profile_saving)
                    .on_press(|s: &mut State| {
                        s.sync_profile_inputs();
                        s.profile_feedback = None;
                    })
                    .build(kit)
                    .key("profile-reset-btn"),
            )
            .child(gradient_button(
                kit,
                "profile-save-btn",
                save_label,
                |s: &mut State| {
                    if s.profile_saving {
                        return;
                    }
                    let new_name = s.profile_name_input.text.trim().to_string();
                    if new_name.is_empty() {
                        s.profile_feedback =
                            Some((true, "Display name cannot be empty".to_string()));
                        return;
                    }
                    let new_bio = s.profile_bio_input.text.clone();
                    let new_status = s.profile_status_input.text.clone();
                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                        s.profile_saving = true;
                        s.profile_feedback = None;
                        net.send(NetCmd::UpdateProfile {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            name: Some(new_name),
                            bio: Some(new_bio),
                            status: Some(new_status),
                        });
                    } else if let Some(u) = &mut s.current_user {
                        u.name = new_name;
                        u.bio = new_bio;
                        u.status = new_status;
                        s.profile_feedback =
                            Some((false, t(s.lang, "profile.saved").to_string()));
                    }
                },
            )),
    );

    let edit_section = col()
        .w_full()
        .gap(8.0)
        .child(
            text(t(lang, "profile.editSection"))
                .font(kit.ty.caption())
                .color(kit.c.text_muted),
        )
        .child(edit_card);

    // Account summary (read-only identity & activity info — settings stay in Settings)
    let total_chats = s.chats.len();
    let unread_total: i64 = s.chats.iter().map(|c| c.unread_count).sum();
    let chats_sub = if unread_total > 0 {
        format!("{total_chats} total · {unread_total} unread")
    } else {
        format!("{total_chats} total")
    };

    let account_list = AtlasList::new()
        .title(t(lang, "settings.account"))
        .bigger_touch(s.bigger_touch)
        .item(
            AtlasListItem::new(t(lang, "profile.handleLabel"))
                .icon(&AT_ICON)
                .trailing(
                    text(format!("@{handle}"))
                        .font(kit.ty.caption())
                        .color(kit.c.text_muted),
                ),
        )
        .item(
            AtlasListItem::new(t(lang, "profile.connectionLabel"))
                .icon(&SERVER_ICON)
                .trailing(
                    text(s.ws_status.label())
                        .font(kit.ty.caption())
                        .color(if s.ws_status == ConnectionState::Online {
                            kit.c.border_focus
                        } else {
                            kit.c.text_muted
                        }),
                ),
        )
        .item(
            AtlasListItem::new(t(lang, "profile.chatsLabel"))
                .icon(&CHATS_ICON)
                .trailing(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(
                            text(chats_sub)
                                .font(kit.ty.caption())
                                .color(kit.c.text_muted),
                        )
                        .child(icon(glyphs::DEFAULT.caret_right, 16.0).color(kit.c.text_muted)),
                )
                .on_press(|s: &mut State| s.screen = Screen::Chat),
        )
        .build(kit);

    let scroll_body = col()
        .w_full()
        .grow(1.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .items_center()
        .padding(20.0)
        .child(
            col()
                .w_full()
                .max_w(560.0)
                .gap(20.0)
                .child(hero_card)
                .child(edit_section)
                .child(account_list)
                .child(el().h(20.0)),
        );

    col()
        .key("screen-profile")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .token_motion(kit.motion.overlay)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(scroll_body)
}
