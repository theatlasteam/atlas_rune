use rune::tok::type_;
use rune::{Color, El, Icon, col, el, icon, row, text};
use rune_kit::{Divider, Kit, PaletteFocus, PaletteSeed, Radius};

pub const APPBAR_H: f32 = 56.0;

// Tabler Icons (MIT License)
pub static BACK_ICON: Icon = Icon {
    name: "tabler-arrow-left",
    view: 24.0,
    body: r#"<path d="M5 12l14 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M5 12l6 6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M5 12l6 -6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static GLOBE_ICON: Icon = Icon {
    name: "tabler-world",
    view: 24.0,
    body: r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3.6 9h16.8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3.6 15h16.8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M11.5 3a17 17 0 0 0 0 18" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12.5 3a17 17 0 0 1 0 18" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SETTINGS_ICON: Icon = Icon {
    name: "tabler-settings",
    view: 24.0,
    body: r#"<path d="M10.325 4.317c.426 -1.756 2.924 -1.756 3.35 0a1.724 1.724 0 0 0 2.573 1.066c1.543 -.94 3.31 .826 2.37 2.37a1.724 1.724 0 0 0 1.065 2.572c1.756 .426 1.756 2.924 0 3.35a1.724 1.724 0 0 0 -1.066 2.573c.94 1.543 -.826 3.31 -2.37 2.37a1.724 1.724 0 0 0 -2.572 1.065c-.426 1.756 -2.924 1.756 -3.35 0a1.724 1.724 0 0 0 -2.573 -1.066c-1.543 .94 -3.31 -.826 -2.37 -2.37a1.724 1.724 0 0 0 -1.065 -2.572c-1.756 -.426 -1.756 -2.924 0 -3.35a1.724 1.724 0 0 0 1.066 -2.573c-.94 -1.543 .826 -3.31 2.37 -2.37c1 .608 2.296 .07 2.572 -1.065z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static PALETTE_ICON: Icon = Icon {
    name: "tabler-palette",
    view: 24.0,
    body: r#"<path d="M12 21a9 9 0 0 1 0 -18c4.97 0 9 3.582 9 8c0 1.06 -.474 2.078 -1.318 2.828c-.844 .75 -1.989 1.172 -3.182 1.172h-2.5a2 2 0 0 0 -1 3.75a1.3 1.3 0 0 1 -1 2.25" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8.5 10.5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" fill="currentColor"/><path d="M12.5 7.5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" fill="currentColor"/><path d="M16.5 10.5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" fill="currentColor"/>"#,
};

pub static USER_ICON: Icon = Icon {
    name: "tabler-user",
    view: 24.0,
    body: r#"<path d="M8 7a4 4 0 1 0 8 0a4 4 0 0 0 -8 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M6 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CAMERA_ICON: Icon = Icon {
    name: "tabler-camera",
    view: 24.0,
    body: r#"<path d="M5 7h1a2 2 0 0 0 2 -2a1 1 0 0 1 1 -1h6a1 1 0 0 1 1 1a2 2 0 0 0 2 2h1a2 2 0 0 1 2 2v9a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-9a2 2 0 0 1 2 -2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9 13a3 3 0 1 0 6 0a3 3 0 0 0 -6 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CHATS_ICON: Icon = Icon {
    name: "tabler-messages",
    view: 24.0,
    body: r#"<path d="M21 14l-3 -3h-7a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1h9a1 1 0 0 1 1 1v10" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M14 15v2a1 1 0 0 1 -1 1h-7l-3 3v-10a1 1 0 0 1 1 -1h2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CHATS_BUBBLE_A: Icon = Icon {
    name: "atlas-chats-bubble-a",
    view: 24.0,
    body: r#"<path d="M4 15v-9a1.5 1.5 0 0 1 1.5 -1.5h9a1.5 1.5 0 0 1 1.5 1.5v5.5a1.5 1.5 0 0 1 -1.5 1.5h-7.5l-3 2z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CHATS_BUBBLE_B: Icon = Icon {
    name: "atlas-chats-bubble-b",
    view: 24.0,
    body: r#"<path d="M17.5 7.5h1a1.5 1.5 0 0 1 1.5 1.5v10.5l-3 -2.25h-7.5a1.5 1.5 0 0 1 -1.5 -1.5v-1.25" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SEND_ICON: Icon = Icon {
    name: "tabler-send",
    view: 24.0,
    body: r#"<path d="M10 14l11 -11" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M21 3l-6.5 18a.55 .55 0 0 1 -1 0l-3.5 -7l-7 -3.5a.55 .55 0 0 1 0 -1l18 -6.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static AT_ICON: Icon = Icon {
    name: "tabler-at",
    view: 24.0,
    body: r#"<path d="M12 12m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M16 12v1.5a2.5 2.5 0 0 0 5 0v-1.5a9 9 0 1 0 -5.5 8.28" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static KEY_ICON: Icon = Icon {
    name: "tabler-key",
    view: 24.0,
    body: r#"<path d="M16.555 3.843l3.602 3.602a2.877 2.877 0 0 1 0 4.069l-2.643 2.643a2.877 2.877 0 0 1 -4.069 0l-.301 -.301l-6.558 6.558a2 2 0 0 1 -1.239 .578l-.175 .008h-1.172a1 1 0 0 1 -.993 -.883l-.007 -.117v-1.172a2 2 0 0 1 .467 -1.284l.119 -.13l.414 -.414h2v-2h2v-2l2.144 -2.144l-.301 -.301a2.877 2.877 0 0 1 0 -4.069l2.643 -2.643a2.877 2.877 0 0 1 4.069 0z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M15 9h.01" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static DEVICE_MOBILE_ICON: Icon = Icon {
    name: "tabler-device-mobile",
    view: 24.0,
    body: r#"<path d="M6 5a2 2 0 0 1 2 -2h8a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-14z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M11 4h2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12 17v.01" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SERVER_ICON: Icon = Icon {
    name: "tabler-server",
    view: 24.0,
    body: r#"<path d="M3 4m0 3a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v2a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3 12m0 3a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v2a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7 8l0 .01" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7 16l0 .01" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static LOGOUT_ICON: Icon = Icon {
    name: "tabler-logout",
    view: 24.0,
    body: r#"<path d="M14 8v-2a2 2 0 0 0 -2 -2h-7a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h7a2 2 0 0 0 2 -2v-2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M9 12h12l-3 -3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M18 15l3 -3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SUN_ICON: Icon = Icon {
    name: "tabler-sun",
    view: 24.0,
    body: r#"<path d="M12 12m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3 12h1m8 -9v1m8 8h1m-9 8v1m-6.4 -15.4l.7 .7m12.1 -.7l-.7 .7m0 11.4l.7 .7m-12.1 -.7l-.7 .7" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static MOON_ICON: Icon = Icon {
    name: "tabler-moon",
    view: 24.0,
    body: r#"<path d="M12 3c.132 0 .263 0 .393 0a7.5 7.5 0 0 0 7.92 12.446a9 9 0 1 1 -8.313 -12.454z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static PLUS_ICON: Icon = Icon {
    name: "tabler-plus",
    view: 24.0,
    body: r#"<path d="M12 5l0 14" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M5 12l14 0" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static USERS_GROUP_ICON: Icon = Icon {
    name: "tabler-users-group",
    view: 24.0,
    body: r#"<path d="M10 13a2 2 0 1 0 4 0a2 2 0 0 0 -4 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8 21v-1a2 2 0 0 1 2 -2h4a2 2 0 0 1 2 2v1" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M15 5a2 2 0 1 0 4 0a2 2 0 0 0 -4 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M17 10h2a2 2 0 0 1 2 2v1" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M5 5a2 2 0 1 0 4 0a2 2 0 0 0 -4 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M3 13v-1a2 2 0 0 1 2 -2h2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SHIELD_ICON: Icon = Icon {
    name: "tabler-shield-lock",
    view: 24.0,
    body: r#"<path d="M12 3a12 12 0 0 0 8.5 3a12 12 0 0 1 -8.5 15a12 12 0 0 1 -8.5 -15a12 12 0 0 0 8.5 -3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12 11m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12 12l0 2.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static LOCK_ICON: Icon = Icon {
    name: "tabler-lock",
    view: 24.0,
    body: r#"<path d="M5 13a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-6z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M11 16a1 1 0 1 0 2 0a1 1 0 0 0 -2 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M8 11v-4a4 4 0 1 1 8 0v4" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static QRCODE_ICON: Icon = Icon {
    name: "tabler-qrcode",
    view: 24.0,
    body: r#"<path d="M4 4m0 1a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7 17l0 .01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M14 4m0 1a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M7 7l0 .01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M4 14m0 1a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M17 7l0 .01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M14 14l3 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M20 14l0 .01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M14 14l0 3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M14 20l3 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M17 17l3 0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M20 17l0 3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static SPARKLES_ICON: Icon = Icon {
    name: "tabler-sparkles",
    view: 24.0,
    body: r#"<path d="M16 18a2 2 0 0 1 2 2a2 2 0 0 1 2 -2a2 2 0 0 1 -2 -2a2 2 0 0 1 -2 2zm0 -12a2 2 0 0 1 2 2a2 2 0 0 1 2 -2a2 2 0 0 1 -2 -2a2 2 0 0 1 -2 2zm-7 12a6 6 0 0 1 6 -6a6 6 0 0 1 -6 -6a6 6 0 0 1 -6 6a6 6 0 0 1 6 6z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CHEVRON_RIGHT_ICON: Icon = Icon {
    name: "tabler-chevron-right",
    view: 24.0,
    body: r#"<path d="M9 6l6 6l-6 6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static CHEVRON_DOWN_ICON: Icon = Icon {
    name: "tabler-chevron-down",
    view: 24.0,
    body: r#"<path d="M6 9l6 6l6 -6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub fn ink_on_accent() -> Color {
    Color::p3(18.0 / 255.0, 14.0 / 255.0, 10.0 / 255.0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccentColor {
    Amber,
    Blue,
    Emerald,
    Rose,
    Violet,
}

impl AccentColor {
    pub const ALL: [AccentColor; 5] = [
        AccentColor::Amber,
        AccentColor::Blue,
        AccentColor::Emerald,
        AccentColor::Rose,
        AccentColor::Violet,
    ];

    pub fn color(self) -> Color {
        match self {
            AccentColor::Amber => Color::p3(245.0 / 255.0, 158.0 / 255.0, 11.0 / 255.0),
            AccentColor::Blue => Color::p3(59.0 / 255.0, 130.0 / 255.0, 246.0 / 255.0),
            AccentColor::Emerald => Color::p3(16.0 / 255.0, 185.0 / 255.0, 129.0 / 255.0),
            AccentColor::Rose => Color::p3(244.0 / 255.0, 63.0 / 255.0, 94.0 / 255.0),
            AccentColor::Violet => Color::p3(139.0 / 255.0, 92.0 / 255.0, 246.0 / 255.0),
        }
    }
}

pub fn amber_light() -> Color {
    Color::p3(245.0 / 255.0, 158.0 / 255.0, 11.0 / 255.0) // #F59E0B
}

pub fn amber_deep() -> Color {
    Color::p3(180.0 / 255.0, 83.0 / 255.0, 9.0 / 255.0) // #B45309
}

pub fn atlas_kit(dark: bool, accent: AccentColor, custom: Option<&CustomTheme>) -> Kit {
    let ac = custom
        .and_then(|c| c.accent.as_deref())
        .and_then(parse_hex_color)
        .unwrap_or_else(|| accent.color());
    let seed = if dark {
        let base = Color::p3(16.0 / 255.0, 15.0 / 255.0, 14.0 / 255.0);
        PaletteSeed {
            bg: Color::p3(
                base.r * 0.94 + ac.r * 0.06,
                base.g * 0.94 + ac.g * 0.06,
                base.b * 0.94 + ac.b * 0.06,
            ),
            fg: Color::p3(246.0 / 255.0, 242.0 / 255.0, 234.0 / 255.0),
            accent: ac,
        }
    } else {
        let base = Color::p3(250.0 / 255.0, 248.0 / 255.0, 244.0 / 255.0);
        PaletteSeed {
            bg: Color::p3(
                base.r * 0.96 + ac.r * 0.04,
                base.g * 0.96 + ac.g * 0.04,
                base.b * 0.96 + ac.b * 0.04,
            ),
            fg: Color::p3(24.0 / 255.0, 20.0 / 255.0, 16.0 / 255.0),
            accent: ac,
        }
    };

    let mut kit = Kit::from_palette_focus(seed, PaletteFocus::Accent);
    if let Some(ct) = custom {
        if let Some(c) = ct.accent.as_deref().and_then(parse_hex_color) {
            kit.c.border_focus = c;
        }
        if let Some(c) = ct.page.as_deref().and_then(parse_hex_color) {
            kit.c.page = c;
        }
        if let Some(c) = ct.layer_01.as_deref().and_then(parse_hex_color) {
            kit.c.layer_01 = c;
        }
        if let Some(c) = ct.layer_02.as_deref().and_then(parse_hex_color) {
            kit.c.layer_02 = c;
        }
        if let Some(c) = ct.text_base.as_deref().and_then(parse_hex_color) {
            kit.c.text_base = c;
        }
        if let Some(c) = ct.text_muted.as_deref().and_then(parse_hex_color) {
            kit.c.text_muted = c;
        }
        if let Some(c) = ct.border_base.as_deref().and_then(parse_hex_color) {
            kit.c.border_base = c;
        }
        if let Some(c) = ct.danger.as_deref().and_then(parse_hex_color) {
            kit.c.danger.fg = c;
        }
    }
    // Crisp, architectural corners — not very rounded
    kit.radius = Radius {
        xs: 2.0,
        sm: 3.0,
        md: 4.0,
        lg: 5.0,
        xl: 6.0,
    };
    kit
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomTheme {
    pub accent: Option<String>,
    pub page: Option<String>,
    pub layer_01: Option<String>,
    pub layer_02: Option<String>,
    pub text_base: Option<String>,
    pub text_muted: Option<String>,
    pub border_base: Option<String>,
    pub danger: Option<String>,
}

impl CustomTheme {
    /// Generate a perceptually uniform dark or light palette in OKLCH from any single hex color.
    pub fn generate_from_seed(seed_hex: &str, dark: bool) -> Option<Self> {
        let (r, g, b) = parse_hex_srgb(seed_hex)?;
        let (_l, c, h) = srgb_to_oklch(r, g, b);
        let accent_c = c.clamp(0.11, 0.21);
        let tint_c = (c * 0.12).clamp(0.008, 0.022);

        if dark {
            Some(CustomTheme {
                accent: Some(oklch_to_hex(0.73, accent_c, h)),
                page: Some(oklch_to_hex(0.145, tint_c * 0.85, h)),
                layer_01: Some(oklch_to_hex(0.185, tint_c, h)),
                layer_02: Some(oklch_to_hex(0.235, tint_c * 1.15, h)),
                text_base: Some(oklch_to_hex(0.945, tint_c * 0.45, h)),
                text_muted: Some(oklch_to_hex(0.67, tint_c * 0.9, h)),
                border_base: Some(oklch_to_hex(0.295, tint_c * 1.2, h)),
                danger: Some(oklch_to_hex(0.66, 0.19, 22.0)),
            })
        } else {
            Some(CustomTheme {
                accent: Some(oklch_to_hex(0.58, accent_c, h)),
                page: Some(oklch_to_hex(0.972, tint_c * 0.5, h)),
                layer_01: Some(oklch_to_hex(0.992, tint_c * 0.3, h)),
                layer_02: Some(oklch_to_hex(0.942, tint_c * 0.75, h)),
                text_base: Some(oklch_to_hex(0.18, tint_c * 0.8, h)),
                text_muted: Some(oklch_to_hex(0.48, tint_c * 0.9, h)),
                border_base: Some(oklch_to_hex(0.86, tint_c * 0.9, h)),
                danger: Some(oklch_to_hex(0.55, 0.20, 22.0)),
            })
        }
    }
}

fn srgb_to_linear(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_f32(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_to_oklch(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let lr = srgb_to_linear(r);
    let lg = srgb_to_linear(g);
    let lb = srgb_to_linear(b);

    let l = (0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb).cbrt();
    let m = (0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb).cbrt();
    let s = (0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb).cbrt();

    let ok_l = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let ok_a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let ok_b = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;

    let c = (ok_a * ok_a + ok_b * ok_b).sqrt();
    let h = ok_b.atan2(ok_a).to_degrees().rem_euclid(360.0);
    (ok_l, c, h)
}

fn oklch_to_hex(ok_l: f32, c: f32, h_deg: f32) -> String {
    let h = h_deg.to_radians();
    let a = c * h.cos();
    let b = c * h.sin();

    let l_ = ok_l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = ok_l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = ok_l - 0.0894841775 * a - 1.2914855480 * b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let lr = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let lg = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let lb = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;

    let r = (linear_to_srgb_f32(lr) * 255.0).round() as u8;
    let g = (linear_to_srgb_f32(lg) * 255.0).round() as u8;
    let bl = (linear_to_srgb_f32(lb) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{bl:02X}")
}

fn parse_hex_srgb(raw: &str) -> Option<(f32, f32, f32)> {
    let hex = raw.trim().trim_start_matches('#');
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some((r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some((r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))
        }
        _ => None,
    }
}

pub fn parse_hex_color(raw: &str) -> Option<Color> {
    let (r, g, b) = parse_hex_srgb(raw)?;
    Some(Color::p3(r, g, b))
}

pub fn color_to_hex(c: Color) -> String {
    let r = (linear_to_srgb_f32(c.r) * 255.0).round() as u8;
    let g = (linear_to_srgb_f32(c.g) * 255.0).round() as u8;
    let b = (linear_to_srgb_f32(c.b) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

pub fn gradient_button_icon<S: 'static>(
    kit: &Kit,
    key: &'static str,
    label: &str,
    glyph: Option<&'static Icon>,
    bigger_touch: bool,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    let ink = ink_on_accent();
    let top = kit.c.border_focus;
    let bottom = Color::p3(top.r * 0.72, top.g * 0.72, top.b * 0.72);
    let h = if bigger_touch { 44.0 } else { 30.0 };
    let px = if bigger_touch { 18.0 } else { 14.0 };
    let mut btn = row()
        .key(key)
        .h(h)
        .px(px)
        .center()
        .gap(6.0)
        .radius(kit.radius.sm)
        .gradient(top, bottom)
        .border(1.0, top.alpha(0.55))
        .role("button")
        .label(label)
        .focusable(true)
        .on_press(on_press)
        .child(text(label).font(type_::BODY).color(ink));
    if let Some(g) = glyph {
        btn = btn.child(icon(g, 14.0).color(ink));
    }
    kit.interactive(btn)
}

pub fn gradient_button<S: 'static>(
    kit: &Kit,
    key: &'static str,
    label: &str,
    on_press: impl Fn(&mut S) + 'static,
) -> El {
    gradient_button_icon(kit, key, label, None, false, on_press)
}

pub struct AtlasListItem {
    lead_icon: Option<&'static Icon>,
    label: String,
    subtitle: Option<String>,
    trailing: Option<El>,
    on_press: Option<Box<dyn FnOnce(El) -> El>>,
}

impl AtlasListItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            lead_icon: None,
            label: label.into(),
            subtitle: None,
            trailing: None,
            on_press: None,
        }
    }

    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.lead_icon = Some(i);
        self
    }

    pub fn subtitle(mut self, s: impl Into<String>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    pub fn trailing(mut self, e: El) -> Self {
        self.trailing = Some(e);
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_press = Some(Box::new(move |el| {
            el.role("button").focusable(true).on_press(f)
        }));
        self
    }
}

pub struct AtlasList {
    title: Option<String>,
    items: Vec<AtlasListItem>,
    bigger_touch: bool,
}

impl AtlasList {
    pub fn new() -> Self {
        Self {
            title: None,
            items: Vec::new(),
            bigger_touch: false,
        }
    }

    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = Some(t.into());
        self
    }

    pub fn bigger_touch(mut self, on: bool) -> Self {
        self.bigger_touch = on;
        self
    }

    pub fn item(mut self, item: AtlasListItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn build(self, kit: &Kit) -> El {
        let row_py = if self.bigger_touch { 10.0 } else { 6.0 };
        let mut content = col().w_full().gap(4.0);
        let len = self.items.len();

        for (idx, item) in self.items.into_iter().enumerate() {
            let mut left = row().gap(10.0).items_center();
            if let Some(ic) = item.lead_icon {
                left = left.child(icon(ic, 16.0).color(kit.c.text_muted));
            }
            let title_col = if let Some(sub) = item.subtitle {
                col()
                    .gap(2.0)
                    .child(text(item.label).font(type_::BODY).color(kit.c.text_base))
                    .child(text(sub).font(kit.ty.caption()).color(kit.c.text_muted))
            } else {
                col().child(text(item.label).font(type_::BODY).color(kit.c.text_base))
            };
            left = left.child(title_col);

            let mut r = row()
                .w_full()
                .py(row_py)
                .justify_between()
                .items_center()
                .child(left);
            if let Some(tr) = item.trailing {
                r = r.child(tr);
            }
            if let Some(bind) = item.on_press {
                r = kit.interactive(bind(r.radius(kit.radius.sm)));
            }

            content = content.child(r);
            if idx + 1 < len {
                content = content.child(Divider::horizontal().build(kit));
            }
        }

        let card = col()
            .w_full()
            .px(14.0)
            .py(6.0)
            .radius(kit.radius.md)
            .fill(kit.c.layer_01)
            .border(1.0, kit.c.border_base)
            .child(content);

        if let Some(title) = self.title {
            col()
                .w_full()
                .gap(8.0)
                .child(
                    text(title)
                        .font(kit.ty.caption())
                        .color(kit.c.text_muted),
                )
                .child(card)
        } else {
            card
        }
    }
}

pub fn status_pill(label: &str, active: bool, kit: &Kit) -> El {
    let dot_color = if active {
        kit.c.border_focus
    } else {
        kit.c.text_muted
    };
    let bg = if active {
        kit.c.border_focus.alpha(0.14)
    } else {
        kit.c.layer_02
    };
    let border = if active {
        kit.c.border_focus.alpha(0.35)
    } else {
        kit.c.border_base
    };
    row()
        .px(8.0)
        .py(3.0)
        .gap(6.0)
        .items_center()
        .radius(999.0)
        .fill(bg)
        .border(1.0, border)
        .child(el().size(6.0, 6.0).radius(3.0).fill(dot_color))
        .child(
            text(label)
                .font(kit.ty.caption())
                .color(if active { kit.c.text_base } else { kit.c.text_muted }),
        )
}
