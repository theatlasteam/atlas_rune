#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Ru => "RU",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::En,
        }
    }
}

pub fn t(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        (Lang::En, "welcome.title") => "Welcome to Atlas",
        (Lang::Ru, "welcome.title") => "Добро пожаловать в Atlas",

        (Lang::En, "welcome.subtitle") => "Private, end-to-end encrypted messaging.",
        (Lang::Ru, "welcome.subtitle") => "Приватные сообщения со сквозным шифрованием.",

        (Lang::En, "welcome.create") => "Create Identity",
        (Lang::Ru, "welcome.create") => "Создать аккаунт",

        (Lang::En, "welcome.signin") => "I already have an account",
        (Lang::Ru, "welcome.signin") => "У меня уже есть аккаунт",

        (Lang::En, "common.back") => "Back",
        (Lang::Ru, "common.back") => "Назад",

        (Lang::En, "common.continue") => "Continue",
        (Lang::Ru, "common.continue") => "Продолжить",

        (Lang::En, "common.checking") => "Checking...",
        (Lang::Ru, "common.checking") => "Проверка...",

        (Lang::En, "handle.entryTitle") => "Enter your handle",
        (Lang::Ru, "handle.entryTitle") => "Введите ваш handle",

        (Lang::En, "handle.entrySubtitle") => "We'll check if this handle is new or already registered.",
        (Lang::Ru, "handle.entrySubtitle") => "Мы проверим, свободен ли этот handle или уже занят.",

        (Lang::En, "profile.title") => "Set up your profile",
        (Lang::Ru, "profile.title") => "Настройте профиль",

        (Lang::En, "profile.subtitle") => "Handle is available! Add an optional display name.",
        (Lang::Ru, "profile.subtitle") => "Handle свободен! Добавьте отображаемое имя (необязательно).",

        (Lang::En, "common.dark") => "Dark",
        (Lang::Ru, "common.dark") => "Тёмная",

        (Lang::En, "common.light") => "Light",
        (Lang::Ru, "common.light") => "Светлая",

        (Lang::En, "handle.title") => "Choose your handle",
        (Lang::Ru, "handle.title") => "Выберите имя пользователя",

        (Lang::En, "handle.subtitle") => "Pick a unique handle and optional display name.",
        (Lang::Ru, "handle.subtitle") => "Укажите уникальный @handle и отображаемое имя.",

        (Lang::En, "handle.placeholder") => "Handle (e.g. elena_vance)",
        (Lang::Ru, "handle.placeholder") => "Handle (например, elena_vance)",

        (Lang::En, "handle.namePlaceholder") => "Display Name (optional)",
        (Lang::Ru, "handle.namePlaceholder") => "Отображаемое имя (необязательно)",

        (Lang::En, "handle.required") => "Enter a handle",
        (Lang::Ru, "handle.required") => "Введите handle",

        (Lang::En, "seed.title") => "Save your recovery phrase",
        (Lang::Ru, "seed.title") => "Сохраните фразу восстановления",

        (Lang::En, "seed.subtitle") => "Write down these 12 words. They are the only way to recover your account.",
        (Lang::Ru, "seed.subtitle") => "Запишите эти 12 слов. Это единственный способ восстановить аккаунт.",

        (Lang::En, "seed.label") => "12-Word Seed Phrase",
        (Lang::Ru, "seed.label") => "Фраза из 12 слов",

        (Lang::En, "seed.regenerate") => "Regenerate",
        (Lang::Ru, "seed.regenerate") => "Обновить",

        (Lang::En, "seed.download") => "Download",
        (Lang::Ru, "seed.download") => "Скачать",

        (Lang::En, "seed.downloaded") => "Saved to Downloads/atlas-recovery-phrase.txt",
        (Lang::Ru, "seed.downloaded") => "Сохранено в Загрузки/atlas-recovery-phrase.txt",

        (Lang::En, "signin.import") => "Import",
        (Lang::Ru, "signin.import") => "Импорт",

        (Lang::En, "signin.importMissing") => "No atlas-recovery-phrase.txt found in Downloads",
        (Lang::Ru, "signin.importMissing") => "Файл atlas-recovery-phrase.txt не найден в Загрузках",

        (Lang::En, "settings.logout") => "Log Out",
        (Lang::Ru, "settings.logout") => "Выйти",

        (Lang::En, "seed.create") => "Create Account",
        (Lang::Ru, "seed.create") => "Создать аккаунт",

        (Lang::En, "seed.creating") => "Creating...",
        (Lang::Ru, "seed.creating") => "Создание...",

        (Lang::En, "signin.title") => "Sign in to Atlas",
        (Lang::Ru, "signin.title") => "Вход в Atlas",

        (Lang::En, "signin.subtitle") => "Enter your handle and 12-word recovery phrase.",
        (Lang::Ru, "signin.subtitle") => "Введите handle и фразу восстановления из 12 слов.",

        (Lang::En, "signin.submit") => "Sign In",
        (Lang::Ru, "signin.submit") => "Войти",

        (Lang::En, "signin.submitting") => "Signing in...",
        (Lang::Ru, "signin.submitting") => "Вход...",

        (Lang::En, "signin.seedRequired") => "Enter your 12-word seed phrase",
        (Lang::Ru, "signin.seedRequired") => "Введите фразу восстановления из 12 слов",

        (Lang::En, "server.title") => "Server URL",
        (Lang::Ru, "server.title") => "Адрес сервера",

        (Lang::En, "server.description") => "Point Atlas at a different backend (local dev, staging, self-hosted).",
        (Lang::Ru, "server.description") => "Укажите другой сервер (локальный, тестовый или свой).",

        (Lang::En, "server.reset") => "Reset to Default",
        (Lang::Ru, "server.reset") => "Сбросить",

        (Lang::En, "server.save") => "Save",
        (Lang::Ru, "server.save") => "Сохранить",

        (Lang::En, "server.saved") => "Saved. New requests will use this server.",
        (Lang::Ru, "server.saved") => "Сохранено. Новые запросы пойдут на этот сервер.",

        (Lang::En, "settings.title") => "Settings",
        (Lang::Ru, "settings.title") => "Настройки",

        (Lang::En, "settings.theme") => "Theme",
        (Lang::Ru, "settings.theme") => "Тема",

        (Lang::En, "settings.language") => "Language",
        (Lang::Ru, "settings.language") => "Язык",

        (Lang::En, "settings.biggerTouch") => "Bigger touch points (Mobile)",
        (Lang::Ru, "settings.biggerTouch") => "Крупные области нажатия (Mobile)",

        (Lang::En, "nav.chats") => "Chats",
        (Lang::Ru, "nav.chats") => "Чаты",

        (Lang::En, "nav.profile") => "Profile",
        (Lang::Ru, "nav.profile") => "Профиль",

        (Lang::En, "nav.settings") => "Settings",
        (Lang::Ru, "nav.settings") => "Настройки",

        (Lang::En, "settings.appearance") => "Appearance",
        (Lang::Ru, "settings.appearance") => "Оформление",

        (Lang::En, "settings.accent") => "Accent Color",
        (Lang::Ru, "settings.accent") => "Акцентный цвет",

        (Lang::En, "settings.developer") => "Developer",
        (Lang::Ru, "settings.developer") => "Разработчик",

        (Lang::En, "settings.account") => "Account",
        (Lang::Ru, "settings.account") => "Аккаунт",

        (Lang::En, "common.edit") => "Edit",
        (Lang::Ru, "common.edit") => "Изменить",

        (Lang::En, "common.search") => "Search",
        (Lang::Ru, "common.search") => "Поиск",

        (Lang::En, "profile.changePhoto") => "Change Photo",
        (Lang::Ru, "profile.changePhoto") => "Сменить фото",

        (Lang::En, "profile.removePhoto") => "Remove Photo",
        (Lang::Ru, "profile.removePhoto") => "Удалить фото",

        (Lang::En, "profile.editSection") => "Profile Details",
        (Lang::Ru, "profile.editSection") => "Данные профиля",

        (Lang::En, "profile.displayName") => "Display Name",
        (Lang::Ru, "profile.displayName") => "Отображаемое имя",

        (Lang::En, "profile.status") => "Status",
        (Lang::Ru, "profile.status") => "Статус",

        (Lang::En, "profile.statusPlaceholder") => "What are you up to?",
        (Lang::Ru, "profile.statusPlaceholder") => "Чем вы заняты?",

        (Lang::En, "profile.bio") => "Bio",
        (Lang::Ru, "profile.bio") => "О себе",

        (Lang::En, "profile.bioPlaceholder") => "A short note about yourself...",
        (Lang::Ru, "profile.bioPlaceholder") => "Коротко о себе...",

        (Lang::En, "profile.save") => "Save Changes",
        (Lang::Ru, "profile.save") => "Сохранить",

        (Lang::En, "profile.saving") => "Saving...",
        (Lang::Ru, "profile.saving") => "Сохранение...",

        (Lang::En, "profile.reset") => "Reset",
        (Lang::Ru, "profile.reset") => "Сбросить",

        (Lang::En, "profile.saved") => "Profile updated",
        (Lang::Ru, "profile.saved") => "Профиль обновлён",

        (Lang::En, "profile.accountSection") => "Account & Security",
        (Lang::Ru, "profile.accountSection") => "Аккаунт и безопасность",

        (Lang::En, "profile.handleLabel") => "Handle",
        (Lang::Ru, "profile.handleLabel") => "Имя пользователя",

        (Lang::En, "profile.securityLabel") => "Two-Factor Security",
        (Lang::Ru, "profile.securityLabel") => "Двухфакторная защита",

        (Lang::En, "profile.securityProtected") => "Protected",
        (Lang::Ru, "profile.securityProtected") => "Включена",

        (Lang::En, "profile.securityNone") => "Not configured",
        (Lang::Ru, "profile.securityNone") => "Не настроена",

        (Lang::En, "profile.connectionLabel") => "Server & Realtime",
        (Lang::Ru, "profile.connectionLabel") => "Сервер и соединение",

        (Lang::En, "profile.chatsLabel") => "Conversations",
        (Lang::Ru, "profile.chatsLabel") => "Переписки",

        (Lang::En, "profile.preferencesSection") => "Quick Preferences",
        (Lang::Ru, "profile.preferencesSection") => "Быстрые настройки",

        (Lang::En, "profile.verified") => "Verified",
        (Lang::Ru, "profile.verified") => "Подтверждён",

        (Lang::En, "profile.manage") => "Manage",
        (Lang::Ru, "profile.manage") => "Настроить",

        (Lang::En, "profile.openChats") => "Open",
        (Lang::Ru, "profile.openChats") => "Открыть",

        (Lang::En, "chat.emptyTitle") => "Select a chat",
        (Lang::Ru, "chat.emptyTitle") => "Выберите чат",

        (Lang::En, "chat.emptySubtitle") => "Choose a conversation or search a @handle to start messaging.",
        (Lang::Ru, "chat.emptySubtitle") => "Выберите переписку или найдите @handle, чтобы написать.",

        (Lang::En, "chat.noMessages") => "No messages yet",
        (Lang::Ru, "chat.noMessages") => "Сообщений пока нет",

        (Lang::En, "chat.messagePlaceholder") => "Message...",
        (Lang::Ru, "chat.messagePlaceholder") => "Сообщение...",

        (Lang::En, "chat.searchPlaceholder") => "Search @handle...",
        (Lang::Ru, "chat.searchPlaceholder") => "Поиск @handle...",

        (Lang::En, "chat.online") => "Online",
        (Lang::Ru, "chat.online") => "В сети",

        (Lang::En, "chat.send") => "Send",
        (Lang::Ru, "chat.send") => "Отправить",

        (Lang::En, "newChat.title") => "New Chat",
        (Lang::Ru, "newChat.title") => "Новый чат",

        (Lang::En, "newChat.empty") => "Search by @handle to start a conversation.",
        (Lang::Ru, "newChat.empty") => "Найдите пользователя по @handle, чтобы начать чат.",

        (Lang::En, "newGroup.title") => "New Group",
        (Lang::Ru, "newGroup.title") => "Новая группа",

        (Lang::En, "newGroup.subtitle") => "Create a group conversation with multiple people.",
        (Lang::Ru, "newGroup.subtitle") => "Создайте групповой чат с несколькими участниками.",

        (Lang::En, "newGroup.namePlaceholder") => "Group name...",
        (Lang::Ru, "newGroup.namePlaceholder") => "Название группы...",

        (Lang::En, "newGroup.create") => "Create Group",
        (Lang::Ru, "newGroup.create") => "Создать группу",

        (Lang::En, "settings.liquidGlass") => "Liquid Glass (Experimental WIP)",
        (Lang::Ru, "settings.liquidGlass") => "Liquid Glass (Экспериментально)",

        (Lang::En, "settings.liquidGlassDesc") => "Refractive glass surfaces powered by liquidrune",
        (Lang::Ru, "settings.liquidGlassDesc") => "Преломляющее стекло на базе liquidrune",

        _ => "",
    }
}
