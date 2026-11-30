use std::time::Instant;

use rune::tok::type_;
use rune::{El, TextEdit, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Menu,
    MenuItem, TextField, glyphs,
};

use crate::i18n::t;
use crate::net::NetCmd;
use crate::state::{
    OnboardingStep, SECRET_TAP_COUNT, SECRET_TAP_WINDOW_SECS, Screen, State, generate_seed_phrase,
    seed_file_path,
};
use crate::theme::{
    AT_ICON, BACK_ICON, GLOBE_ICON, KEY_ICON, SETTINGS_ICON, USER_ICON, amber_deep, amber_light,
    gradient_button_icon,
};

pub fn on_logo_tap(s: &mut State) {
    let now = Instant::now();
    let within_window = s
        .logo_last_tap
        .map(|prev| now.duration_since(prev).as_secs_f64() <= SECRET_TAP_WINDOW_SECS)
        .unwrap_or(false);
    if within_window {
        s.logo_tap_count = s.logo_tap_count.saturating_add(1);
    } else {
        s.logo_tap_count = 1;
    }
    s.logo_last_tap = Some(now);

    if s.logo_tap_count >= SECRET_TAP_COUNT {
        s.logo_tap_count = 0;
        s.logo_last_tap = None;
        s.server_url_input = TextEdit::new(s.config.api_base());
        s.server_url_saved = false;
        s.server_dialog_open = true;
    }
}

pub fn logo_view(s: &State, size: f32) -> El {
    let inner = if let Some(img) = &s.logo_image {
        el().size(size, size).pixels(img.pixels())
    } else {
        el().size(size, size)
            .radius(4.0)
            .gradient(amber_light(), amber_deep())
    };
    el().key("atlas-logo")
        .role("button")
        .label("Atlas")
        .focusable(true)
        .on_press(on_logo_tap)
        .child(inner)
}

fn download_seed_phrase(s: &mut State) {
    let Some(path) = seed_file_path() else {
        s.auth_error = Some("Could not locate Downloads folder".to_string());
        return;
    };
    let content = format!(
        "Atlas Recovery Phrase (@{})\n\n{}\n",
        s.handle.text.trim(),
        s.seed_words.join(" ")
    );
    match std::fs::write(&path, content) {
        Ok(()) => {
            s.auth_error = None;
            s.seed_saved_msg = Some(t(s.lang, "seed.downloaded").to_string());
        }
        Err(e) => {
            s.auth_error = Some(format!("Failed to save seed phrase: {e}"));
        }
    }
}

fn import_seed_phrase(s: &mut State) {
    let Some(path) = seed_file_path() else {
        s.auth_error = Some(t(s.lang, "signin.importMissing").to_string());
        return;
    };
    match std::fs::read_to_string(&path) {
        Ok(raw) => {
            let phrase = raw
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .trim()
                .to_string();
            if phrase.is_empty() {
                s.auth_error = Some(t(s.lang, "signin.importMissing").to_string());
            } else {
                s.auth_error = None;
                s.recovery_phrase = TextEdit::new(phrase);
            }
        }
        Err(_) => {
            s.auth_error = Some(t(s.lang, "signin.importMissing").to_string());
        }
    }
}

fn check_handle_step(s: &mut State) {
    if s.auth_busy {
        return;
    }
    let handle = s.handle.text.trim().to_string();
    if handle.is_empty() {
        s.auth_error = Some(t(s.lang, "handle.required").to_string());
        return;
    }
    let Some(net) = s.net.clone() else {
        s.auth_error = Some("Network client not initialized".to_string());
        return;
    };
    s.auth_error = None;
    s.auth_busy = true;
    net.send(NetCmd::CheckHandle {
        base: s.config.api_base(),
        handle,
    });
}

fn submit_auth(s: &mut State) {
    if s.auth_busy {
        return;
    }
    let handle = s.handle.text.trim().to_string();
    if handle.is_empty() {
        s.auth_error = Some(t(s.lang, "handle.required").to_string());
        return;
    }
    let Some(net) = s.net.clone() else {
        s.auth_error = Some("Network client not initialized".to_string());
        return;
    };
    let base = s.config.api_base();
    s.auth_error = None;
    s.auth_busy = true;

    match s.onboarding_step {
        OnboardingStep::CreateSeed => {
            let name = {
                let n = s.display_name.text.trim();
                if n.is_empty() {
                    handle.clone()
                } else {
                    n.to_string()
                }
            };
            let seed_phrase = s.seed_words.join(" ");
            net.send(NetCmd::Register {
                base,
                handle,
                name,
                seed_phrase,
            });
        }
        OnboardingStep::SignIn => {
            let seed_phrase = s.recovery_phrase.text.trim().to_string();
            if seed_phrase.is_empty() {
                s.auth_busy = false;
                s.auth_error = Some(t(s.lang, "signin.seedRequired").to_string());
                return;
            }
            net.send(NetCmd::Login {
                base,
                handle,
                seed_phrase,
            });
        }
        OnboardingStep::Verify2fa => {
            let Some(challenge_token) = s.two_fa_challenge_token.clone() else {
                s.auth_busy = false;
                s.onboarding_step = OnboardingStep::SignIn;
                return;
            };
            let method = s.two_fa_selected_method.clone();
            let code = s.two_fa_code_input.text.trim().to_string();
            net.send(NetCmd::Verify2fa {
                base,
                challenge_token,
                method,
                code,
            });
        }
        OnboardingStep::Welcome | OnboardingStep::EnterHandle | OnboardingStep::CreateProfile => {
            s.auth_busy = false;
        }
    }
}

pub fn onboarding_view(s: &State, kit: &Kit, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let lang_btn = IconButton::new(&GLOBE_ICON)
        .variant(IconButtonVariant::Ghost)
        .label("Language")
        .on_press(|s: &mut State| s.lang_menu_open = !s.lang_menu_open)
        .build(kit)
        .key("toggle-lang");

    let lang_menu = Menu::new("lang-menu")
        .trigger(lang_btn)
        .open(s.lang_menu_open)
        .item(
            MenuItem::new("English")
                .checked(lang == crate::i18n::Lang::En)
                .on_select(|s: &mut State| {
                    s.lang = crate::i18n::Lang::En;
                    s.lang_menu_open = false;
                }),
        )
        .item(
            MenuItem::new("Русский")
                .checked(lang == crate::i18n::Lang::Ru)
                .on_select(|s: &mut State| {
                    s.lang = crate::i18n::Lang::Ru;
                    s.lang_menu_open = false;
                }),
        )
        .on_close(|s: &mut State| s.lang_menu_open = false)
        .build(kit, overlays);

    let top_bar = row()
        .w_full()
        .justify_between()
        .items_center()
        .child(if s.onboarding_step == OnboardingStep::Welcome {
            el().size(1.0, 1.0)
        } else {
            IconButton::new(&BACK_ICON)
                .variant(IconButtonVariant::Ghost)
                .label(t(lang, "common.back"))
                .on_press(|s: &mut State| {
                    s.auth_error = None;
                    s.auth_busy = false;
                    s.onboarding_step = match s.onboarding_step {
                        OnboardingStep::Verify2fa => OnboardingStep::SignIn,
                        OnboardingStep::CreateSeed => OnboardingStep::CreateProfile,
                        OnboardingStep::CreateProfile | OnboardingStep::SignIn => {
                            OnboardingStep::EnterHandle
                        }
                        OnboardingStep::EnterHandle | OnboardingStep::Welcome => {
                            OnboardingStep::Welcome
                        }
                    };
                })
                .build(kit)
                .key("onboarding-back")
        })
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(lang_menu)
                .child(
                    IconButton::new(&SETTINGS_ICON)
                        .variant(IconButtonVariant::Ghost)
                        .label(t(lang, "settings.title"))
                        .on_press(|s: &mut State| {
                            s.settings_return = s.screen;
                            s.screen = Screen::Settings;
                        })
                        .build(kit)
                        .key("open-settings"),
                ),
        );

    let step_key = match s.onboarding_step {
        OnboardingStep::Welcome => "step-welcome",
        OnboardingStep::EnterHandle => "step-handle",
        OnboardingStep::CreateProfile => "step-profile",
        OnboardingStep::CreateSeed => "step-seed",
        OnboardingStep::SignIn => "step-signin",
        OnboardingStep::Verify2fa => "step-verify-2fa",
    };

    let mut content = match s.onboarding_step {
        OnboardingStep::Welcome => col()
            .w_full()
            .items_center()
            .gap(16.0)
            .child(logo_view(s, 68.0))
            .child(
                col()
                    .items_center()
                    .gap(6.0)
                    .child(
                        text(t(lang, "welcome.title"))
                            .font(rune::TextStyle { size: 28.0, ..type_::TITLE }.lh(34.0))
                            .color(kit.c.text_base),
                    )
                    .child(
                        text(t(lang, "welcome.subtitle"))
                            .font(type_::BODY)
                            .color(kit.c.text_muted),
                    ),
            )
            .child(gradient_button_icon(
                kit,
                "start-continue",
                t(lang, "common.continue"),
                Some(&glyphs::ARROW_RIGHT),
                s.bigger_touch,
                |s: &mut State| {
                    s.auth_error = None;
                    s.onboarding_step = OnboardingStep::EnterHandle;
                },
            )),
        OnboardingStep::EnterHandle => col()
            .w_full()
            .gap(12.0)
            .child(
                col()
                    .gap(4.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(icon(&AT_ICON, 16.0).color(kit.c.border_focus))
                            .child(
                                text(t(lang, "handle.entryTitle"))
                                    .font(type_::TITLE)
                                    .color(kit.c.text_base),
                            ),
                    )
                    .child(
                        text(t(lang, "handle.entrySubtitle"))
                            .font(kit.ty.caption())
                            .color(kit.c.text_muted)
                            .wrap(),
                    ),
            )
            .child(
                TextField::new(t(lang, "handle.placeholder"), &s.handle)
                    .hide_label()
                    .on_edit(|s: &mut State| &mut s.handle)
                    .build(kit),
            )
            .child(
                row()
                    .w_full()
                    .justify_end()
                    .child(gradient_button_icon(
                        kit,
                        "check-handle-btn",
                        if s.auth_busy {
                            t(lang, "common.checking")
                        } else {
                            t(lang, "common.continue")
                        },
                        if s.auth_busy {
                            None
                        } else {
                            Some(&glyphs::ARROW_RIGHT)
                        },
                        s.bigger_touch,
                        check_handle_step,
                    )),
            ),
        OnboardingStep::CreateProfile => col()
            .w_full()
            .gap(12.0)
            .child(
                col()
                    .gap(4.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(icon(&USER_ICON, 16.0).color(kit.c.border_focus))
                            .child(
                                text(t(lang, "profile.title"))
                                    .font(type_::TITLE)
                                    .color(kit.c.text_base),
                            ),
                    )
                    .child(
                        text(t(lang, "profile.subtitle"))
                            .font(kit.ty.caption())
                            .color(kit.c.text_muted)
                            .wrap(),
                    ),
            )
            .child(
                TextField::new(t(lang, "handle.namePlaceholder"), &s.display_name)
                    .hide_label()
                    .on_edit(|s: &mut State| &mut s.display_name)
                    .build(kit),
            )
            .child(
                row()
                    .w_full()
                    .justify_end()
                    .child(gradient_button_icon(
                        kit,
                        "next-seed",
                        t(lang, "common.continue"),
                        Some(&glyphs::ARROW_RIGHT),
                        s.bigger_touch,
                        |s: &mut State| {
                            s.auth_error = None;
                            s.onboarding_step = OnboardingStep::CreateSeed;
                        },
                    )),
            ),
        OnboardingStep::CreateSeed => {
            let mut word_grid = col().gap(6.0).w_full();
            for chunk in s.seed_words.chunks(4) {
                let mut r = row().gap(6.0).w_full();
                for (idx, word) in chunk.iter().enumerate() {
                    let num = s
                        .seed_words
                        .iter()
                        .position(|w| std::ptr::eq(*w, *word))
                        .unwrap_or(idx)
                        + 1;
                    r = r.child(
                        el().grow(1.0)
                            .px(8.0)
                            .py(5.0)
                            .radius(kit.radius.xs)
                            .fill(kit.c.layer_02)
                            .border(1.0, kit.c.border_base)
                            .child(
                                text(format!("{num}. {word}"))
                                    .font(kit.ty.caption())
                                    .color(kit.c.text_base),
                            ),
                    );
                }
                word_grid = word_grid.child(r);
            }

            col()
                .w_full()
                .gap(12.0)
                .child(
                    col()
                        .gap(4.0)
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(icon(&KEY_ICON, 16.0).color(kit.c.border_focus))
                                .child(
                                    text(t(lang, "seed.title"))
                                        .font(type_::TITLE)
                                        .color(kit.c.text_base),
                                ),
                        )
                        .child(
                            text(t(lang, "seed.subtitle"))
                                .font(kit.ty.caption())
                                .color(kit.c.text_muted)
                                .wrap(),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            text(t(lang, "seed.label"))
                                .font(kit.ty.caption())
                                .color(kit.c.text_muted),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .child(
                                    Button::new(t(lang, "seed.download"))
                                        .variant(ButtonVariant::Outline)
                                        .on_press(download_seed_phrase)
                                        .build(kit)
                                        .key("download-seed"),
                                )
                                .child(
                                    Button::new(t(lang, "seed.regenerate"))
                                        .variant(ButtonVariant::Outline)
                                        .on_press(|s: &mut State| {
                                            s.seed_saved_msg = None;
                                            s.seed_words = generate_seed_phrase();
                                        })
                                        .build(kit)
                                        .key("regen-seed"),
                                ),
                        ),
                )
                .child(word_grid)
                .child(if let Some(msg) = &s.seed_saved_msg {
                    text(msg).font(kit.ty.caption()).color(kit.c.border_focus)
                } else {
                    el().size(0.0, 0.0)
                })
                .child(
                    row()
                        .w_full()
                        .justify_end()
                        .child(gradient_button_icon(
                            kit,
                            "enter-atlas",
                            if s.auth_busy {
                                t(lang, "seed.creating")
                            } else {
                                t(lang, "seed.create")
                            },
                            if s.auth_busy {
                                None
                            } else {
                                Some(glyphs::DEFAULT.check)
                            },
                            s.bigger_touch,
                            submit_auth,
                        )),
                )
        }
        OnboardingStep::Verify2fa => {
            let mut method_row = row().gap(6.0);
            for m in &s.two_fa_methods {
                let m_clone = m.clone();
                let active = s.two_fa_selected_method == *m;
                let label = match m.as_str() {
                    "totp" => "Authenticator",
                    "pin" => "PIN",
                    "backup_codes" => "Backup Code",
                    "device_approval" => "Device Approval",
                    _ => m.as_str(),
                };
                method_row = method_row.child(
                    Button::new(label)
                        .variant(if active {
                            ButtonVariant::default()
                        } else {
                            ButtonVariant::Outline
                        })
                        .on_press(move |s: &mut State| {
                            s.two_fa_selected_method = m_clone.clone();
                            s.two_fa_code_input = rune::TextEdit::new("");
                        })
                        .build(kit),
                );
            }
            let prompt = match s.two_fa_selected_method.as_str() {
                "totp" => "Enter the 6-digit code from your authenticator app.",
                "pin" => "Enter your 6-digit Security PIN.",
                "backup_codes" => "Enter one of your single-use backup codes (e.g. A1B2C-D3E4F).",
                "device_approval" => "Approve this login from an already signed-in device, then press Verify.",
                _ => "Enter your verification code.",
            };
            let mut c = col()
                .w_full()
                .gap(12.0)
                .child(
                    text("Two-Factor Verification")
                        .color(kit.c.text_base),
                )
                .child(text(prompt).color(kit.c.text_muted))
                .child(method_row);

            if s.two_fa_selected_method != "device_approval" {
                c = c.child(
                    TextField::new("Verification code", &s.two_fa_code_input)
                        .on_edit(|s: &mut State| &mut s.two_fa_code_input)
                        .build(kit)
                        .key("2fa-code-input"),
                );
            }
            c.child(
                Button::new(if s.auth_busy { "Verifying..." } else { "Verify" })
                    .variant(ButtonVariant::default())
                    .disabled(s.auth_busy)
                    .on_press(|s: &mut State| submit_auth(s))
                    .build(kit)
                    .key("2fa-verify-btn"),
            )
        }
        OnboardingStep::SignIn => col()
            .w_full()
            .gap(12.0)
            .child(
                col()
                    .gap(4.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(icon(&KEY_ICON, 16.0).color(kit.c.border_focus))
                            .child(
                                text(t(lang, "signin.title"))
                                    .font(type_::TITLE)
                                    .color(kit.c.text_base),
                            )
                            .child(
                                Badge::new(format!("@{}", s.handle.text.trim()))
                                    .variant(BadgeVariant::Accent)
                                    .build(kit),
                            ),
                    )
                    .child(
                        text(t(lang, "signin.subtitle"))
                            .font(kit.ty.caption())
                            .color(kit.c.text_muted),
                    ),
            )
            .child(
                TextField::new(t(lang, "seed.label"), &s.recovery_phrase)
                    .hide_label()
                    .on_edit(|s: &mut State| &mut s.recovery_phrase)
                    .build(kit),
            )
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        Button::new(t(lang, "signin.import"))
                            .variant(ButtonVariant::Outline)
                            .on_press(import_seed_phrase)
                            .build(kit)
                            .key("import-seed"),
                    )
                    .child(gradient_button_icon(
                        kit,
                        "enter-atlas",
                        if s.auth_busy {
                            t(lang, "signin.submitting")
                        } else {
                            t(lang, "signin.submit")
                        },
                        if s.auth_busy {
                            None
                        } else {
                            Some(&glyphs::ARROW_RIGHT)
                        },
                        s.bigger_touch,
                        submit_auth,
                    )),
            ),
    };

    if let Some(err) = &s.auth_error {
        content = content.child(
            el().w_full()
                .px(10.0)
                .py(7.0)
                .radius(kit.radius.xs)
                .fill(rune::Color::p3(180.0 / 255.0, 40.0 / 255.0, 40.0 / 255.0).alpha(0.18))
                .border(1.0, rune::Color::p3(220.0 / 255.0, 70.0 / 255.0, 70.0 / 255.0).alpha(0.5))
                .child(
                    text(err)
                        .font(kit.ty.caption())
                        .color(rune::Color::p3(252.0 / 255.0, 165.0 / 255.0, 165.0 / 255.0))
                        .wrap(),
                ),
        );
    }

    col()
        .w_full()
        .h_full()
        .padding(20.0)
        .fill(kit.c.page)
        .child(top_bar)
        .child(
            el().grow(1.0)
                .w_full()
                .center()
                .child(
                    el().key(step_key)
                        .w_full()
                        .max_w(420.0)
                        .token_motion(kit.motion.overlay)
                        .child(content),
                ),
        )
}
