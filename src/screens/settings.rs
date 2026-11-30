use std::time::Instant;

use rune::tok::type_;
use rune::{El, ScrollSpec, TextEdit, col, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Dialog, Divider, IconButton, IconButtonVariant, Kit, Menu,
    MenuItem, SegmentedControl, Switch, TextField, glyphs,
};

use crate::config;
use crate::i18n::t;
use crate::net::NetCmd;
use crate::state::{OnboardingStep, SECRET_TAP_COUNT, SECRET_TAP_WINDOW_SECS, Screen, State};
use crate::theme::{
    APPBAR_H, AccentColor, AtlasList, AtlasListItem, BACK_ICON, CHEVRON_DOWN_ICON,
    CHEVRON_RIGHT_ICON, CustomTheme, DEVICE_MOBILE_ICON, GLOBE_ICON, KEY_ICON, LOCK_ICON,
    LOGOUT_ICON, MOON_ICON, PALETTE_ICON, QRCODE_ICON, SERVER_ICON, SHIELD_ICON, SPARKLES_ICON,
    SUN_ICON, gradient_button, parse_hex_color,
};

fn on_settings_appbar_tap(s: &mut State) {
    let now = Instant::now();
    let within_window = s
        .settings_last_tap
        .map(|prev| now.duration_since(prev).as_secs_f64() <= SECRET_TAP_WINDOW_SECS)
        .unwrap_or(false);
    if within_window {
        s.settings_tap_count = s.settings_tap_count.saturating_add(1);
    } else {
        s.settings_tap_count = 1;
    }
    s.settings_last_tap = Some(now);

    if s.settings_tap_count >= SECRET_TAP_COUNT {
        s.settings_tap_count = 0;
        s.settings_last_tap = None;
        if s.dev_mode {
            s.dev_mode = false;
        } else {
            s.dev_warning_open = true;
        }
    }
}

fn logout_user(s: &mut State) {
    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
        net.send(NetCmd::Logout {
            base: s.config.api_base(),
            token: tok.to_string(),
        });
    } else {
        s.config.set_auth_token(None);
        s.current_user = None;
        s.onboarding_step = OnboardingStep::Welcome;
        s.screen = Screen::Onboarding;
    }
}

pub fn server_config_dialog(s: &State, kit: &Kit, layer: &mut Vec<El>) {
    let preview_ws = config::ws_url_for(&s.server_url_input.text);
    let mut body = col()
        .gap(10.0)
        .w_full()
        .padding(16.0)
        .child(
            TextField::new("Server URL", &s.server_url_input)
                .placeholder("http://127.0.0.1:8080")
                .on_edit(|s: &mut State| &mut s.server_url_input)
                .build(kit)
                .key("server-url-input"),
        )
        .child(
            text(format!("Realtime: {preview_ws}"))
                .font(kit.ty.caption())
                .color(kit.c.text_muted),
        );

    if s.server_url_saved {
        body = body.child(
            text(t(s.lang, "server.saved"))
                .font(kit.ty.caption())
                .color(kit.c.border_focus),
        );
    }

    body = body.child(
        row()
            .w_full()
            .justify_between()
            .gap(8.0)
            .child(
                Button::new(t(s.lang, "server.reset"))
                    .variant(ButtonVariant::Outline)
                    .disabled(!s.config.is_overridden())
                    .on_press(|s: &mut State| {
                        s.config.set_server_url(None);
                        s.server_url_input = TextEdit::new(s.config.api_base());
                        s.server_url_saved = true;
                    })
                    .build(kit)
                    .key("server-url-reset"),
            )
            .child(gradient_button(
                kit,
                "server-url-save",
                t(s.lang, "server.save"),
                |s: &mut State| {
                    let raw = s.server_url_input.text.trim().to_string();
                    if !raw.is_empty() {
                        s.config.set_server_url(Some(&raw));
                        s.server_url_input = TextEdit::new(s.config.api_base());
                        s.server_url_saved = true;
                    }
                },
            )),
    );

    Dialog::new("server-config", t(s.lang, "server.title"))
        .open(s.server_dialog_open)
        .description(t(s.lang, "server.description"))
        .fit()
        .on_close(|s: &mut State| s.server_dialog_open = false)
        .child(body)
        .build(kit, layer);
}

pub fn settings_view(s: &State, kit: &Kit, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;

    let show_back = s.current_user.is_none();
    let mut appbar = row()
        .key("settings-appbar")
        .w_full()
        .h(APPBAR_H)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .fill(kit.c.layer_01)
        .focusable(true)
        .on_press(on_settings_appbar_tap);

    if show_back {
        appbar = appbar.child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(lang, "common.back"))
                .on_press(|s: &mut State| s.screen = s.settings_return)
                .build(kit)
                .key("settings-back"),
        );
    }

    let appbar = appbar.child(
        text(t(lang, "settings.title"))
            .font(type_::TITLE)
            .color(kit.c.text_base),
    );

    let appbar_menu = Menu::new("dev-warning-menu")
        .trigger(appbar)
        .open(s.dev_warning_open)
        .item(
            MenuItem::new("Developers only — messing with this menu is dangerous").disabled(true),
        )
        .separator()
        .item(
            MenuItem::new("Unlock Developer Menu").on_select(|s: &mut State| {
                s.dev_mode = true;
                s.dev_warning_open = false;
            }),
        )
        .item(MenuItem::new("Cancel").on_select(|s: &mut State| {
            s.dev_warning_open = false;
        }))
        .on_close(|s: &mut State| s.dev_warning_open = false)
        .build(kit, overlays);

    let general_list = AtlasList::new()
        .bigger_touch(s.bigger_touch)
        .item(
            AtlasListItem::new(t(lang, "settings.appearance"))
                .icon(&PALETTE_ICON)
                .trailing(icon(glyphs::DEFAULT.caret_right, 16.0).color(kit.c.text_muted))
                .on_press(|s: &mut State| s.screen = Screen::Appearance),
        )
        .build(kit);

    let dev_list = AtlasList::new()
        .title(t(lang, "settings.developer"))
        .bigger_touch(s.bigger_touch)
        .item(
            AtlasListItem::new(t(lang, "settings.biggerTouch"))
                .icon(&DEVICE_MOBILE_ICON)
                .trailing(
                    Switch::new(s.bigger_touch)
                        .control_size(if s.bigger_touch {
                            ControlSize::Large
                        } else {
                            ControlSize::Regular
                        })
                        .on_toggle(|s: &mut State| s.bigger_touch = !s.bigger_touch)
                        .build(kit)
                        .key("settings-bigger-touch"),
                ),
        )
        .item(
            AtlasListItem::new(t(lang, "server.title"))
                .icon(&SERVER_ICON)
                .trailing(
                    Button::new(t(lang, "common.edit"))
                        .variant(ButtonVariant::Outline)
                        .on_press(|s: &mut State| {
                            s.server_url_input = TextEdit::new(s.config.api_base());
                            s.server_url_saved = false;
                            s.server_dialog_open = true;
                        })
                        .build(kit)
                        .key("settings-server-url"),
                ),
        )
        .item(
            AtlasListItem::new("Theme & Color Editor")
                .icon(&PALETTE_ICON)
                .trailing(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(
                            text(if s.custom_theme_enabled { "Custom" } else { "Default" })
                                .font(kit.ty.caption())
                                .color(if s.custom_theme_enabled {
                                    kit.c.border_focus
                                } else {
                                    kit.c.text_muted
                                }),
                        )
                        .child(icon(glyphs::DEFAULT.caret_right, 16.0).color(kit.c.text_muted)),
                )
                .on_press(|s: &mut State| {
                    s.sync_theme_inputs();
                    s.screen = Screen::ThemeEditor;
                }),
        )
        .build(kit);

    let mut list_col = col()
        .w_full()
        .max_w(560.0)
        .gap(16.0)
        .child(general_list);

    if s.dev_mode {
        list_col = list_col.child(dev_list);
        if s.current_user.is_some() {
            let secret_btn = AtlasList::new()
                .title("Secret Menu")
                .bigger_touch(s.bigger_touch)
                .item(
                    AtlasListItem::new("Visual Feature Flags")
                        .icon(&SPARKLES_ICON)
                        .trailing(icon(glyphs::DEFAULT.caret_right, 16.0).color(kit.c.text_muted))
                        .on_press(|s: &mut State| s.screen = Screen::SecretMenu),
                )
                .build(kit);
            list_col = list_col.child(secret_btn);
        }
    }

    if s.current_user.is_some() {
        let account_list = AtlasList::new()
            .title(t(lang, "settings.account"))
            .bigger_touch(s.bigger_touch)
            .item(
                AtlasListItem::new("Security & 2FA")
                    .icon(&SHIELD_ICON)
                    .trailing(icon(glyphs::DEFAULT.caret_right, 16.0).color(kit.c.text_muted))
                    .on_press(|s: &mut State| {
                        s.two_fa_message = None;
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(crate::net::NetCmd::Load2faStatus {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                            });
                        }
                        s.screen = Screen::Security2fa;
                    }),
            )
            .item(
                AtlasListItem::new(t(lang, "settings.logout"))
                    .icon(&LOGOUT_ICON)
                    .trailing(
                        Button::new(t(lang, "settings.logout"))
                            .variant(ButtonVariant::Danger)
                            .on_press(logout_user)
                            .build(kit)
                            .key("settings-logout"),
                    ),
            )
            .build(kit);
        list_col = list_col.child(account_list);
    }

    let scroll_body = col()
        .w_full()
        .grow(1.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .items_center()
        .padding(20.0)
        .child(list_col.child(el().h(20.0)));

    col()
        .key("screen-settings")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .token_motion(kit.motion.overlay)
        .child(appbar_menu)
        .child(Divider::horizontal().build(kit))
        .child(scroll_body)
}

pub fn appearance_view(s: &State, kit: &Kit) -> El {
    let lang = s.lang;
    let appbar = row()
        .w_full()
        .h(APPBAR_H)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .fill(kit.c.layer_01)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(lang, "common.back"))
                .on_press(|s: &mut State| s.screen = Screen::Settings)
                .build(kit)
                .key("appearance-back"),
        )
        .child(
            text(t(lang, "settings.appearance"))
                .font(type_::TITLE)
                .color(kit.c.text_base),
        );

    let mut swatches = row().gap(6.0).items_center();
    for accent in AccentColor::ALL {
        let selected = s.accent == accent;
        let dot = el()
            .size(22.0, 22.0)
            .radius(11.0)
            .fill(accent.color())
            .border(
                if selected { 2.0 } else { 1.0 },
                if selected {
                    kit.c.text_base
                } else {
                    kit.c.border_base
                },
            )
            .focusable(true)
            .on_press(move |s: &mut State| s.accent = accent);
        swatches = swatches.child(kit.interactive(dot));
    }

    let list = AtlasList::new()
        .title(t(lang, "settings.appearance"))
        .bigger_touch(s.bigger_touch)
        .item(
            AtlasListItem::new(t(lang, "settings.theme"))
                .icon(if s.dark { &MOON_ICON } else { &SUN_ICON })
                .trailing(
                    SegmentedControl::new(
                        &[t(lang, "common.dark"), t(lang, "common.light")],
                        Some(if s.dark { 0 } else { 1 }),
                    )
                    .on_pick(|s: &mut State, i, _tx| s.dark = i == 0)
                    .build(kit)
                    .key("settings-theme"),
                ),
        )
        .item(
            AtlasListItem::new(t(lang, "settings.accent"))
                .icon(&PALETTE_ICON)
                .trailing(swatches),
        )
        .item(
            AtlasListItem::new(t(lang, "settings.language"))
                .icon(&GLOBE_ICON)
                .trailing(
                    Button::new(lang.label())
                        .variant(ButtonVariant::Outline)
                        .on_press(|s: &mut State| s.lang = s.lang.toggle())
                        .build(kit)
                        .key("settings-lang"),
                ),
        )
        .build(kit);

    col()
        .key("screen-appearance")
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
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .items_center()
                .padding(20.0)
                .child(el().w_full().max_w(560.0).child(list)),
        )
}

pub fn secret_menu_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(56.0)
        .padding(12.0)
        .items_center()
        .gap(8.0)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label("Back")
                .on_press(|s: &mut State| s.screen = Screen::Settings)
                .build(kit)
                .key("secret-back"),
        )
        .child(icon(&SPARKLES_ICON, 20.0).color(kit.c.border_focus))
        .child(text("Secret Menu — Visual Flags").color(kit.c.text_base));

    let visual_flags: Vec<_> = s
        .feature_flags
        .iter()
        .filter(|f| f.scope == "user_visual" && f.enabled)
        .cloned()
        .collect();

    let mut body = col().w_full().grow(1.0).padding(16.0).gap(10.0);

    if visual_flags.is_empty() {
        body = body.child(
            AtlasList::new()
                .title("User Visual Flags")
                .bigger_touch(s.bigger_touch)
                .item(
                    AtlasListItem::new("No visual flags available")
                        .icon(&SPARKLES_ICON)
                        .subtitle("Connect to a server with visual feature flags enabled."),
                )
                .build(kit),
        );
    } else {
        for flag in visual_flags {
            let is_expanded = s.expanded_flag_key.as_deref() == Some(&flag.key);
            let is_on = flag.user_enabled.unwrap_or(false);
            let key_for_expand = flag.key.clone();
            let key_disable = flag.key.clone();
            let key_enable = flag.key.clone();
            let val_for_enable = flag
                .user_value
                .clone()
                .or_else(|| Some(flag.default_value.clone()));
            let val_for_disable = flag
                .user_value
                .clone()
                .or_else(|| Some(flag.default_value.clone()));

            let status_text = if is_on {
                if flag.key == "bio_fonts" {
                    format!("Enabled ({})", s.bio_font())
                } else {
                    "Enabled".to_string()
                }
            } else {
                "Disabled".to_string()
            };

            let header = row()
                .w_full()
                .padding(12.0)
                .items_center()
                .justify_between()
                .child(
                    row()
                        .items_center()
                        .gap(10.0)
                        .child(icon(&SPARKLES_ICON, 18.0).color(kit.c.border_focus))
                        .child(
                            col()
                                .gap(2.0)
                                .child(text(&flag.label).color(kit.c.text_base))
                                .child(text(status_text).color(kit.c.text_muted)),
                        ),
                )
                .child(
                    IconButton::new(if is_expanded {
                        &CHEVRON_DOWN_ICON
                    } else {
                        &CHEVRON_RIGHT_ICON
                    })
                    .variant(IconButtonVariant::Ghost)
                    .label("Expand")
                    .on_press(move |s: &mut State| {
                        if s.expanded_flag_key.as_deref() == Some(&key_for_expand) {
                            s.expanded_flag_key = None;
                        } else {
                            s.expanded_flag_key = Some(key_for_expand.clone());
                        }
                    })
                    .build(kit),
                );

            let mut card = col()
                .w_full()
                .fill(kit.c.layer_02)
                .border(1.0, kit.c.border_base)
                .child(header);

            if is_expanded {
                let mode_row = row()
                    .gap(8.0)
                    .child(
                        Button::new("Disabled")
                            .variant(if !is_on {
                                ButtonVariant::default()
                            } else {
                                ButtonVariant::Outline
                            })
                            .on_press(move |s: &mut State| {
                                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                    net.send(NetCmd::UpdateUserFlag {
                                        base: s.config.api_base(),
                                        token: tok.to_string(),
                                        key: key_disable.clone(),
                                        enabled: false,
                                        value: val_for_disable.clone(),
                                    });
                                }
                            })
                            .build(kit),
                    )
                    .child(
                        Button::new("Enabled")
                            .variant(if is_on {
                                ButtonVariant::default()
                            } else {
                                ButtonVariant::Outline
                            })
                            .on_press(move |s: &mut State| {
                                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                    net.send(NetCmd::UpdateUserFlag {
                                        base: s.config.api_base(),
                                        token: tok.to_string(),
                                        key: key_enable.clone(),
                                        enabled: true,
                                        value: val_for_enable.clone(),
                                    });
                                }
                            })
                            .build(kit),
                    );

                let mut details = col()
                    .w_full()
                    .padding(12.0)
                    .gap(10.0)
                    .child(text(&flag.description).color(kit.c.text_muted))
                    .child(
                        col()
                            .gap(6.0)
                            .child(text("Mode").color(kit.c.text_base))
                            .child(mode_row),
                    );

                if flag.key == "bio_fonts" {
                    let current_font = s.bio_font().to_string();
                    let mut font_row = row().gap(8.0);
                    for font_name in ["default", "serif", "mono", "rounded"] {
                        let f_str = font_name.to_string();
                        let active = is_on && current_font == font_name;
                        font_row = font_row.child(
                            Button::new(font_name)
                                .variant(if active {
                                    ButtonVariant::default()
                                } else {
                                    ButtonVariant::Outline
                                })
                                .on_press(move |s: &mut State| {
                                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                        net.send(NetCmd::UpdateUserFlag {
                                            base: s.config.api_base(),
                                            token: tok.to_string(),
                                            key: "bio_fonts".to_string(),
                                            enabled: true,
                                            value: Some(serde_json::json!({ "font": f_str })),
                                        });
                                    }
                                })
                                .build(kit),
                        );
                    }
                    details = details.child(
                        col()
                            .gap(6.0)
                            .child(text("Font Style").color(kit.c.text_base))
                            .child(font_row),
                    );
                }

                card = card
                    .child(Divider::horizontal().build(kit))
                    .child(details);
            }

            body = body.child(card);
        }
    }

    col()
        .key("screen-secret-menu")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(body)
}

pub fn security_2fa_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(APPBAR_H)
        .px(12.0)
        .items_center()
        .gap(8.0)
        .fill(kit.c.layer_01)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label("Back")
                .on_press(|s: &mut State| s.screen = Screen::Settings)
                .build(kit)
                .key("2fa-back"),
        )
        .child(icon(&SHIELD_ICON, 18.0).color(kit.c.border_focus))
        .child(text("Security & 2FA").font(type_::TITLE).color(kit.c.text_base));

    let st = s.two_fa_status.as_ref();
    let totp_on = st.map(|x| x.totp_enabled).unwrap_or(false);
    let pin_on = st.map(|x| x.pin_enabled).unwrap_or(false);
    let dev_on = st.map(|x| x.device_approval_enabled).unwrap_or(false);
    let backup_count = st.map(|x| x.backup_codes_remaining).unwrap_or(0);

    let trailing_status = |label: String, active: bool| {
        row()
            .gap(6.0)
            .items_center()
            .child(
                text(label)
                    .font(kit.ty.caption())
                    .color(if active { kit.c.border_focus } else { kit.c.text_muted }),
            )
            .child(icon(glyphs::DEFAULT.caret_right, 16.0).color(kit.c.text_muted))
    };

    let list = AtlasList::new()
        .title("Two-Factor Methods")
        .bigger_touch(s.bigger_touch)
        .item(
            AtlasListItem::new("Authenticator App (TOTP)")
                .icon(&QRCODE_ICON)
                .trailing(trailing_status(
                    if totp_on { "Active".into() } else { "Off".into() },
                    totp_on,
                ))
                .on_press(|s: &mut State| {
                    s.two_fa_message = None;
                    s.screen = Screen::SetupTotp;
                }),
        )
        .item(
            AtlasListItem::new("Security PIN")
                .icon(&LOCK_ICON)
                .trailing(trailing_status(
                    if pin_on { "Active".into() } else { "Off".into() },
                    pin_on,
                ))
                .on_press(|s: &mut State| {
                    s.two_fa_message = None;
                    s.screen = Screen::SetupPin;
                }),
        )
        .item(
            AtlasListItem::new("Backup Recovery Codes")
                .icon(&KEY_ICON)
                .trailing(trailing_status(format!("{backup_count} left"), backup_count > 0))
                .on_press(|s: &mut State| {
                    s.two_fa_message = None;
                    s.screen = Screen::SetupBackupCodes;
                }),
        )
        .item(
            AtlasListItem::new("Trusted-Device Approval")
                .icon(&DEVICE_MOBILE_ICON)
                .trailing(trailing_status(
                    if dev_on { "Active".into() } else { "Off".into() },
                    dev_on,
                ))
                .on_press(|s: &mut State| {
                    s.two_fa_message = None;
                    s.screen = Screen::SetupDeviceApproval;
                }),
        )
        .build(kit);

    col()
        .key("screen-security-2fa")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .items_center()
                .padding(20.0)
                .child(el().w_full().max_w(560.0).child(list)),
        )
}

pub fn setup_totp_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(56.0)
        .padding(12.0)
        .items_center()
        .gap(8.0)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label("Back")
                .on_press(|s: &mut State| s.screen = Screen::Security2fa)
                .build(kit),
        )
        .child(icon(&QRCODE_ICON, 20.0).color(kit.c.border_focus))
        .child(text("Authenticator App (TOTP)").color(kit.c.text_base));

    let totp_on = s.two_fa_status.as_ref().map(|x| x.totp_enabled).unwrap_or(false);
    let mut body = col().w_full().grow(1.0).padding(16.0).gap(14.0);

    if let Some(msg) = &s.two_fa_message {
        body = body.child(text(msg).color(kit.c.text_muted));
    }

    if totp_on {
        body = body
            .child(text("Authenticator app 2FA is currently active.").color(kit.c.text_base))
            .child(
                Button::new("Disable Authenticator 2FA")
                    .variant(ButtonVariant::Danger)
                    .on_press(|s: &mut State| {
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(NetCmd::Disable2faMethod {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                                method: "totp".to_string(),
                            });
                        }
                    })
                    .build(kit),
            );
    } else if let Some(setup) = &s.totp_setup {
        body = body
            .child(text("1. Add this secret key to your authenticator app:").color(kit.c.text_base))
            .child(
                col()
                    .padding(12.0)
                    .fill(kit.c.layer_02)
                    .border(1.0, kit.c.border_base)
                    .child(text(&setup.secret).color(kit.c.text_base)),
            )
            .child(text("2. Enter the 6-digit code from your app to confirm:").color(kit.c.text_base))
            .child(
                TextField::new("6-digit code", &s.totp_confirm_input)
                    .on_edit(|s: &mut State| &mut s.totp_confirm_input)
                    .build(kit),
            )
            .child(
                Button::new("Verify & Enable")
                    .variant(ButtonVariant::default())
                    .on_press(|s: &mut State| {
                        let code = s.totp_confirm_input.text.trim().to_string();
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(NetCmd::TotpConfirm {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                                code,
                            });
                        }
                    })
                    .build(kit),
            );
    } else {
        body = body
            .child(text("Use an authenticator app (like 1Password, Authy, or Google Authenticator) for 6-digit rotating codes.").color(kit.c.text_muted))
            .child(
                Button::new("Generate Secret Key")
                    .variant(ButtonVariant::default())
                    .on_press(|s: &mut State| {
                        if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                            net.send(NetCmd::TotpSetup {
                                base: s.config.api_base(),
                                token: tok.to_string(),
                            });
                        }
                    })
                    .build(kit),
            );
    }

    col()
        .key("screen-setup-totp")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(body)
}

pub fn setup_pin_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(56.0)
        .padding(12.0)
        .items_center()
        .gap(8.0)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label("Back")
                .on_press(|s: &mut State| s.screen = Screen::Security2fa)
                .build(kit),
        )
        .child(icon(&LOCK_ICON, 20.0).color(kit.c.border_focus))
        .child(text("Security PIN").color(kit.c.text_base));

    let pin_on = s.two_fa_status.as_ref().map(|x| x.pin_enabled).unwrap_or(false);
    let mut body = col()
        .w_full()
        .grow(1.0)
        .padding(16.0)
        .gap(14.0)
        .child(text("Set a 6-digit Security PIN as a second factor when signing in.").color(kit.c.text_muted));

    if let Some(msg) = &s.two_fa_message {
        body = body.child(text(msg).color(kit.c.text_muted));
    }

    body = body
        .child(
            TextField::new("6-digit PIN", &s.pin_input)
                .on_edit(|s: &mut State| &mut s.pin_input)
                .build(kit),
        )
        .child(
            Button::new(if pin_on { "Update PIN" } else { "Enable PIN" })
                .variant(ButtonVariant::default())
                .on_press(|s: &mut State| {
                    let pin = s.pin_input.text.trim().to_string();
                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                        net.send(NetCmd::Set2faPin {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            pin,
                        });
                    }
                })
                .build(kit),
        );

    if pin_on {
        body = body.child(
            Button::new("Disable Security PIN")
                .variant(ButtonVariant::Danger)
                .on_press(|s: &mut State| {
                    if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                        net.send(NetCmd::Disable2faMethod {
                            base: s.config.api_base(),
                            token: tok.to_string(),
                            method: "pin".to_string(),
                        });
                    }
                })
                .build(kit),
        );
    }

    col()
        .key("screen-setup-pin")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(body)
}

pub fn setup_backup_codes_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(56.0)
        .padding(12.0)
        .items_center()
        .gap(8.0)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label("Back")
                .on_press(|s: &mut State| s.screen = Screen::Security2fa)
                .build(kit),
        )
        .child(icon(&KEY_ICON, 20.0).color(kit.c.border_focus))
        .child(text("Backup Recovery Codes").color(kit.c.text_base));

    let backup_count = s
        .two_fa_status
        .as_ref()
        .map(|x| x.backup_codes_remaining)
        .unwrap_or(0);

    let mut body = col()
        .w_full()
        .grow(1.0)
        .padding(16.0)
        .gap(14.0)
        .child(text(format!("You have {backup_count} unused single-use backup codes.")).color(kit.c.text_muted));

    if let Some(msg) = &s.two_fa_message {
        body = body.child(text(msg).color(kit.c.text_muted));
    }

    body = body.child(
        Button::new("Generate 8 New Codes")
            .variant(ButtonVariant::default())
            .on_press(|s: &mut State| {
                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                    net.send(NetCmd::RegenerateBackupCodes {
                        base: s.config.api_base(),
                        token: tok.to_string(),
                    });
                }
            })
            .build(kit),
    );

    if !s.backup_codes.is_empty() {
        let mut grid = col()
            .padding(12.0)
            .gap(6.0)
            .fill(kit.c.layer_02)
            .border(1.0, kit.c.border_base);
        for c in &s.backup_codes {
            grid = grid.child(text(c).color(kit.c.text_base));
        }
        body = body.child(grid);
    }

    col()
        .key("screen-setup-backup-codes")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(body)
}

pub fn setup_device_approval_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(56.0)
        .padding(12.0)
        .items_center()
        .gap(8.0)
        .child(
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label("Back")
                .on_press(|s: &mut State| s.screen = Screen::Security2fa)
                .build(kit),
        )
        .child(icon(&DEVICE_MOBILE_ICON, 20.0).color(kit.c.border_focus))
        .child(text("Trusted-Device Approval").color(kit.c.text_base));

    let dev_on = s
        .two_fa_status
        .as_ref()
        .map(|x| x.device_approval_enabled)
        .unwrap_or(false);

    let mut body = col()
        .w_full()
        .grow(1.0)
        .padding(16.0)
        .gap(14.0)
        .child(text("When enabled, new logins can be approved from an already signed-in device.").color(kit.c.text_muted));

    if let Some(msg) = &s.two_fa_message {
        body = body.child(text(msg).color(kit.c.text_muted));
    }

    body = body.child(
        AtlasList::new()
            .bigger_touch(s.bigger_touch)
            .item(
                AtlasListItem::new("Trusted-Device Approval")
                    .icon(&DEVICE_MOBILE_ICON)
                    .subtitle(if dev_on { "Enabled" } else { "Disabled" })
                    .trailing(
                        Switch::new(dev_on)
                            .on_toggle(move |s: &mut State| {
                                if let (Some(net), Some(tok)) = (&s.net, s.config.auth_token()) {
                                    net.send(NetCmd::SetDeviceApproval {
                                        base: s.config.api_base(),
                                        token: tok.to_string(),
                                        enabled: !dev_on,
                                    });
                                }
                            })
                            .build(kit),
                    ),
            )
            .build(kit),
    );

    col()
        .key("screen-setup-device-approval")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(body)
}

pub fn theme_editor_view(s: &State, kit: &Kit) -> El {
    let appbar = row()
        .w_full()
        .h(APPBAR_H)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .fill(kit.c.layer_01)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    IconButton::new(&BACK_ICON)
                        .variant(IconButtonVariant::Ghost)
                        .label("Back")
                        .on_press(|s: &mut State| s.screen = Screen::Settings)
                        .build(kit)
                        .key("theme-editor-back"),
                )
                .child(
                    text("Theme & Color Editor")
                        .font(type_::TITLE)
                        .color(kit.c.text_base),
                ),
        )
        .child(
            Button::new("Reset")
                .variant(ButtonVariant::Outline)
                .disabled(!s.custom_theme_enabled)
                .on_press(|s: &mut State| {
                    s.custom_theme_enabled = false;
                    s.custom_theme = CustomTheme::default();
                    s.sync_theme_inputs();
                })
                .build(kit)
                .key("theme-editor-reset"),
        );

    // 1. Generate from any single color
    let seed_preview = parse_hex_color(&s.theme_seed_input.text).unwrap_or(kit.c.border_focus);
    let mut presets = row().gap(6.0).items_center();
    for hex in ["#F59E0B", "#06B6D4", "#10B981", "#FB7185", "#6366F1", "#EAB308", "#DC2626"] {
        let col_val = parse_hex_color(hex).unwrap_or(kit.c.border_focus);
        let hex_str = hex.to_string();
        let chip = el()
            .size(22.0, 22.0)
            .radius(kit.radius.sm)
            .fill(col_val)
            .border(1.0, kit.c.border_base)
            .focusable(true)
            .on_press(move |s: &mut State| {
                s.theme_seed_input = TextEdit::new(&hex_str);
                if let Some(gen) = CustomTheme::generate_from_seed(&hex_str, s.dark) {
                    s.custom_theme = gen;
                    s.custom_theme_enabled = true;
                    s.sync_theme_inputs();
                }
            });
        presets = presets.child(kit.interactive(chip));
    }

    let seed_card = col()
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(kit.radius.md)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    el().size(28.0, 28.0)
                        .radius(kit.radius.sm)
                        .fill(seed_preview)
                        .border(1.0, kit.c.border_base),
                )
                .child(
                    el().grow(1.0).child(
                        TextField::new("Seed Hex Color", &s.theme_seed_input)
                            .hide_label()
                            .placeholder("#F59E0B")
                            .on_edit(|s: &mut State| &mut s.theme_seed_input)
                            .build(kit)
                            .key("theme-seed-input"),
                    ),
                )
                .child(gradient_button(
                    kit,
                    "theme-generate-btn",
                    "Generate",
                    |s: &mut State| {
                        let raw = s.theme_seed_input.text.trim().to_string();
                        if let Some(gen) = CustomTheme::generate_from_seed(&raw, s.dark) {
                            s.custom_theme = gen;
                            s.custom_theme_enabled = true;
                            s.sync_theme_inputs();
                        } else {
                            s.theme_editor_error =
                                Some("Enter a valid hex color like #38BDF8".to_string());
                        }
                    },
                )),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text("Quick Seeds")
                        .font(kit.ty.caption())
                        .color(kit.c.text_muted),
                )
                .child(presets),
        );

    let seed_section = col()
        .w_full()
        .gap(8.0)
        .child(
            text("Generate From One Color")
                .font(kit.ty.caption())
                .color(kit.c.text_muted),
        )
        .child(seed_card);

    // 2. Individual token editor
    let color_row = |label: &'static str,
                     key: &'static str,
                     edit: &TextEdit,
                     fallback: rune::Color,
                     on_edit: fn(&mut State) -> &mut TextEdit| {
        let swatch = parse_hex_color(&edit.text).unwrap_or(fallback);
        row()
            .w_full()
            .py(6.0)
            .gap(10.0)
            .items_center()
            .justify_between()
            .child(
                row()
                    .gap(10.0)
                    .items_center()
                    .child(
                        el().size(20.0, 20.0)
                            .radius(kit.radius.sm)
                            .fill(swatch)
                            .border(1.0, kit.c.border_base),
                    )
                    .child(text(label).font(type_::BODY).color(kit.c.text_base)),
            )
            .child(
                el().w(124.0).child(
                    TextField::new(label, edit)
                        .hide_label()
                        .placeholder("#RRGGBB")
                        .on_edit(on_edit)
                        .build(kit)
                        .key(key),
                ),
            )
    };

    let mut tokens_card = col()
        .w_full()
        .px(14.0)
        .py(8.0)
        .gap(4.0)
        .radius(kit.radius.md)
        .fill(kit.c.layer_01)
        .border(1.0, kit.c.border_base)
        .child(color_row(
            "Accent",
            "theme-tok-accent",
            &s.theme_accent_input,
            kit.c.border_focus,
            |s| &mut s.theme_accent_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Page Background",
            "theme-tok-page",
            &s.theme_page_input,
            kit.c.page,
            |s| &mut s.theme_page_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Surface (Layer 01)",
            "theme-tok-l1",
            &s.theme_layer01_input,
            kit.c.layer_01,
            |s| &mut s.theme_layer01_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Elevated (Layer 02)",
            "theme-tok-l2",
            &s.theme_layer02_input,
            kit.c.layer_02,
            |s| &mut s.theme_layer02_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Primary Text",
            "theme-tok-text",
            &s.theme_text_base_input,
            kit.c.text_base,
            |s| &mut s.theme_text_base_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Muted Text",
            "theme-tok-muted",
            &s.theme_text_muted_input,
            kit.c.text_muted,
            |s| &mut s.theme_text_muted_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Border",
            "theme-tok-border",
            &s.theme_border_base_input,
            kit.c.border_base,
            |s| &mut s.theme_border_base_input,
        ))
        .child(Divider::horizontal().build(kit))
        .child(color_row(
            "Danger",
            "theme-tok-danger",
            &s.theme_danger_input,
            kit.c.danger.fg,
            |s| &mut s.theme_danger_input,
        ));

    if let Some(err) = &s.theme_editor_error {
        tokens_card = tokens_card.child(
            text(err)
                .font(kit.ty.caption())
                .color(kit.c.danger.fg),
        );
    }

    tokens_card = tokens_card.child(
        row()
            .w_full()
            .py(8.0)
            .justify_end()
            .gap(8.0)
            .child(gradient_button(
                kit,
                "theme-apply-btn",
                "Apply Colors",
                |s: &mut State| {
                    let fields = [
                        (&s.theme_accent_input.text, "Accent"),
                        (&s.theme_page_input.text, "Page Background"),
                        (&s.theme_layer01_input.text, "Surface (Layer 01)"),
                        (&s.theme_layer02_input.text, "Elevated (Layer 02)"),
                        (&s.theme_text_base_input.text, "Primary Text"),
                        (&s.theme_text_muted_input.text, "Muted Text"),
                        (&s.theme_border_base_input.text, "Border"),
                        (&s.theme_danger_input.text, "Danger"),
                    ];
                    for (val, name) in fields {
                        if !val.trim().is_empty() && parse_hex_color(val).is_none() {
                            s.theme_editor_error =
                                Some(format!("Invalid hex for {name}: {val}"));
                            return;
                        }
                    }
                    let opt = |t: &str| {
                        let trimmed = t.trim();
                        if trimmed.is_empty() {
                            None
                        } else {
                            Some(trimmed.to_string())
                        }
                    };
                    s.custom_theme = CustomTheme {
                        accent: opt(&s.theme_accent_input.text),
                        page: opt(&s.theme_page_input.text),
                        layer_01: opt(&s.theme_layer01_input.text),
                        layer_02: opt(&s.theme_layer02_input.text),
                        text_base: opt(&s.theme_text_base_input.text),
                        text_muted: opt(&s.theme_text_muted_input.text),
                        border_base: opt(&s.theme_border_base_input.text),
                        danger: opt(&s.theme_danger_input.text),
                    };
                    s.custom_theme_enabled = true;
                    s.theme_editor_error = None;
                },
            )),
    );

    let tokens_section = col()
        .w_full()
        .gap(8.0)
        .child(
            text("Individual Colors")
                .font(kit.ty.caption())
                .color(kit.c.text_muted),
        )
        .child(tokens_card);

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
                .child(seed_section)
                .child(tokens_section)
                .child(el().h(20.0)),
        );

    col()
        .key("screen-theme-editor")
        .w_full()
        .h_full()
        .fill(kit.c.page)
        .token_motion(kit.motion.overlay)
        .child(appbar)
        .child(Divider::horizontal().build(kit))
        .child(scroll_body)
}

