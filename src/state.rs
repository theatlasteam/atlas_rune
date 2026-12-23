use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
use std::time::Instant;

use rune::{AppHandle, Image, ImageCache, TextEdit};

use crate::api::{
    ChatDto, FeatureFlagDto, FolderDto, MessageDto, SessionDto, TotpSetupDto, TwoFactorStatusDto,
    UserDto,
};
use crate::config::ServerConfig;
use crate::i18n::Lang;
use crate::net::{ConnectionState, NetClient};
use crate::theme::{AccentColor, CustomTheme, atlas_kit, color_to_hex};

pub const SECRET_TAP_COUNT: u8 = 7;
pub const SECRET_TAP_WINDOW_SECS: f64 = 2.5;

const WORDS: &[&str] = &[
    "amber", "anchor", "atlas", "beacon", "cedar", "cipher", "cloud", "compass",
    "copper", "crest", "dawn", "drift", "echo", "ember", "fable", "flint",
    "forge", "frost", "glade", "grain", "harbor", "haven", "horizon", "ivory",
    "jasper", "lantern", "lumen", "marble", "meadow", "meridian", "mist", "north",
    "obsidian", "ochre", "orbit", "pebble", "prism", "quartz", "raven", "ridge",
    "ripple", "sable", "saffron", "sage", "signal", "slate", "solstice", "spark",
    "spire", "summit", "timber", "topaz", "trail", "umbra", "velvet", "vertex",
    "vesper", "voyage", "willow", "zenith",
];

pub fn generate_seed_phrase() -> Vec<&'static str> {
    (0..12)
        .map(|_| {
            let mut h = RandomState::new().build_hasher();
            h.write_u8(1);
            let idx = (h.finish() as usize) % WORDS.len();
            WORDS[idx]
        })
        .collect()
}

pub fn seed_file_path() -> Option<PathBuf> {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .map(|d| d.join("atlas-recovery-phrase.txt"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Onboarding,
    Chat,
    NewChat,
    NewGroup,
    Profile,
    Settings,
    Appearance,
    SecretMenu,
    Security2fa,
    SetupTotp,
    SetupPin,
    SetupBackupCodes,
    SetupDeviceApproval,
    ThemeEditor,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnboardingStep {
    Welcome,
    EnterHandle,
    CreateProfile,
    CreateSeed,
    SignIn,
    Verify2fa,
}

pub struct State {
    pub dark: bool,
    pub accent: AccentColor,
    pub bigger_touch: bool,
    pub lang: Lang,
    pub lang_menu_open: bool,
    pub fab_menu_open: bool,
    pub screen: Screen,
    pub settings_return: Screen,
    pub onboarding_step: OnboardingStep,
    pub handle: TextEdit,
    pub display_name: TextEdit,
    pub seed_words: Vec<&'static str>,
    pub recovery_phrase: TextEdit,
    // Chat state
    pub chats: Vec<ChatDto>,
    pub active_chat_id: Option<String>,
    pub messages_by_chat: HashMap<String, Vec<MessageDto>>,
    pub user_search_results: Vec<UserDto>,
    pub chat_search: TextEdit,
    pub group_name: TextEdit,
    pub group_selected_members: Vec<UserDto>,
    pub message_draft: TextEdit,
    pub reply_to_message: Option<MessageDto>,
    pub editing_message_id: Option<String>,
    pub selected_message_id: Option<String>,
    pub typing_by_chat: HashMap<String, String>,
    pub chat_menu_open: bool,
    pub msg_search_open: bool,
    pub msg_search_input: TextEdit,
    pub msg_search_results: Vec<MessageDto>,
    pub folders: Vec<FolderDto>,
    pub active_folder_id: Option<String>,
    pub sessions: Vec<SessionDto>,
    // Networking & config
    pub config: ServerConfig,
    pub net: Option<NetClient>,
    pub ws_status: ConnectionState,
    pub current_user: Option<UserDto>,
    pub auth_busy: bool,
    pub auth_error: Option<String>,
    pub seed_saved_msg: Option<String>,
    // Logo & secret server-config dialog
    pub logo_cache: Option<ImageCache>,
    pub logo_image: Option<Image>,
    pub chat_bg_dark: Option<Image>,
    pub chat_bg_light: Option<Image>,
    pub avatar_cache: HashMap<String, Image>,
    pub logo_tap_count: u8,
    pub logo_last_tap: Option<Instant>,
    pub server_dialog_open: bool,
    pub server_url_input: TextEdit,
    pub server_url_saved: bool,
    pub dev_mode: bool,
    pub dev_warning_open: bool,
    pub settings_tap_count: u8,
    pub settings_last_tap: Option<Instant>,
    // Navbar icon click animations
    pub app_handle: Option<AppHandle<State>>,
    pub nav_chats_kicking: bool,
    pub nav_chats_gen: u64,
    pub nav_profile_kicking: bool,
    pub nav_profile_gen: u64,
    pub nav_settings_spins: u32,
    // Feature flags (server-backed)
    pub feature_flags: Vec<FeatureFlagDto>,
    pub expanded_flag_key: Option<String>,
    // Multi-method 2FA
    pub two_fa_challenge_token: Option<String>,
    pub two_fa_methods: Vec<String>,
    pub two_fa_selected_method: String,
    pub two_fa_code_input: TextEdit,
    pub two_fa_status: Option<TwoFactorStatusDto>,
    pub totp_setup: Option<TotpSetupDto>,
    pub totp_confirm_input: TextEdit,
    pub pin_input: TextEdit,
    pub backup_codes: Vec<String>,
    pub two_fa_message: Option<String>,
    // Profile editor
    pub profile_name_input: TextEdit,
    pub profile_bio_input: TextEdit,
    pub profile_status_input: TextEdit,
    pub profile_saving: bool,
    pub profile_feedback: Option<(bool, String)>,
    // Advanced theme editor (dev)
    pub custom_theme_enabled: bool,
    pub custom_theme: CustomTheme,
    pub theme_seed_input: TextEdit,
    pub theme_accent_input: TextEdit,
    pub theme_page_input: TextEdit,
    pub theme_layer01_input: TextEdit,
    pub theme_layer02_input: TextEdit,
    pub theme_text_base_input: TextEdit,
    pub theme_text_muted_input: TextEdit,
    pub theme_border_base_input: TextEdit,
    pub theme_danger_input: TextEdit,
    pub theme_editor_error: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        let config = ServerConfig::load();
        let api_base = config.api_base();
        Self {
            dark: true,
            accent: AccentColor::Amber,
            bigger_touch: false,
            lang: Lang::En,
            lang_menu_open: false,
            fab_menu_open: false,
            screen: Screen::Onboarding,
            settings_return: Screen::Onboarding,
            onboarding_step: OnboardingStep::Welcome,
            handle: TextEdit::new(""),
            display_name: TextEdit::new(""),
            seed_words: generate_seed_phrase(),
            recovery_phrase: TextEdit::new(""),
            chats: Vec::new(),
            active_chat_id: None,
            messages_by_chat: HashMap::new(),
            user_search_results: Vec::new(),
            chat_search: TextEdit::new(""),
            group_name: TextEdit::new(""),
            group_selected_members: Vec::new(),
            message_draft: TextEdit::new(""),
            reply_to_message: None,
            editing_message_id: None,
            selected_message_id: None,
            typing_by_chat: HashMap::new(),
            chat_menu_open: false,
            msg_search_open: false,
            msg_search_input: TextEdit::new(""),
            msg_search_results: Vec::new(),
            folders: Vec::new(),
            active_folder_id: None,
            sessions: Vec::new(),
            config,
            net: None,
            ws_status: ConnectionState::Offline,
            current_user: None,
            auth_busy: false,
            auth_error: None,
            seed_saved_msg: None,
            logo_cache: None,
            logo_image: None,
            chat_bg_dark: None,
            chat_bg_light: None,
            avatar_cache: HashMap::new(),
            logo_tap_count: 0,
            logo_last_tap: None,
            server_dialog_open: false,
            server_url_input: TextEdit::new(api_base),
            server_url_saved: false,
            dev_mode: false,
            dev_warning_open: false,
            settings_tap_count: 0,
            settings_last_tap: None,
            app_handle: None,
            nav_chats_kicking: false,
            nav_chats_gen: 0,
            nav_profile_kicking: false,
            nav_profile_gen: 0,
            nav_settings_spins: 0,
            feature_flags: Vec::new(),
            expanded_flag_key: None,
            two_fa_challenge_token: None,
            two_fa_methods: Vec::new(),
            two_fa_selected_method: "totp".to_string(),
            two_fa_code_input: TextEdit::new(""),
            two_fa_status: None,
            totp_setup: None,
            totp_confirm_input: TextEdit::new(""),
            pin_input: TextEdit::new(""),
            backup_codes: Vec::new(),
            two_fa_message: None,
            profile_name_input: TextEdit::new(""),
            profile_bio_input: TextEdit::new(""),
            profile_status_input: TextEdit::new(""),
            profile_saving: false,
            profile_feedback: None,
            custom_theme_enabled: false,
            custom_theme: CustomTheme::default(),
            theme_seed_input: TextEdit::new("#F59E0B"),
            theme_accent_input: TextEdit::new(""),
            theme_page_input: TextEdit::new(""),
            theme_layer01_input: TextEdit::new(""),
            theme_layer02_input: TextEdit::new(""),
            theme_text_base_input: TextEdit::new(""),
            theme_text_muted_input: TextEdit::new(""),
            theme_border_base_input: TextEdit::new(""),
            theme_danger_input: TextEdit::new(""),
            theme_editor_error: None,
        }
    }
}

impl State {
    pub fn sync_theme_inputs(&mut self) {
        let custom = if self.custom_theme_enabled {
            Some(&self.custom_theme)
        } else {
            None
        };
        let kit = atlas_kit(self.dark, self.accent, custom);
        self.theme_accent_input = TextEdit::new(color_to_hex(kit.c.border_focus));
        self.theme_page_input = TextEdit::new(color_to_hex(kit.c.page));
        self.theme_layer01_input = TextEdit::new(color_to_hex(kit.c.layer_01));
        self.theme_layer02_input = TextEdit::new(color_to_hex(kit.c.layer_02));
        self.theme_text_base_input = TextEdit::new(color_to_hex(kit.c.text_base));
        self.theme_text_muted_input = TextEdit::new(color_to_hex(kit.c.text_muted));
        self.theme_border_base_input = TextEdit::new(color_to_hex(kit.c.border_base));
        self.theme_danger_input = TextEdit::new(color_to_hex(kit.c.danger.fg));
        self.theme_seed_input = TextEdit::new(color_to_hex(kit.c.border_focus));
        self.theme_editor_error = None;
    }
    pub fn sync_profile_inputs(&mut self) {
        if let Some(u) = &self.current_user {
            self.profile_name_input = TextEdit::new(&u.name);
            self.profile_bio_input = TextEdit::new(&u.bio);
            self.profile_status_input = TextEdit::new(&u.status);
        } else {
            self.profile_name_input = TextEdit::new("");
            self.profile_bio_input = TextEdit::new("");
            self.profile_status_input = TextEdit::new("");
        }
    }
    pub fn flag_enabled(&self, key: &str) -> bool {
        if let Some(f) = self.feature_flags.iter().find(|f| f.key == key) {
            if !f.enabled {
                return false;
            }
            if f.scope == "user_visual" {
                return f.user_enabled.unwrap_or(false);
            }
            return true;
        }
        false
    }

    pub fn bio_font(&self) -> &str {
        if let Some(f) = self.feature_flags.iter().find(|f| f.key == "bio_fonts") {
            if f.enabled && f.user_enabled.unwrap_or(false) {
                if let Some(font) = f
                    .user_value
                    .as_ref()
                    .and_then(|v| v.get("font"))
                    .and_then(|v| v.as_str())
                {
                    return font;
                }
            }
        }
        "default"
    }
}
