use yew::prelude::*;

pub const DEFAULT_LOCALE: &str = "en";

pub struct Language {
    pub code: &'static str,
    /// Name in the language itself, so readers find it whatever the current locale is.
    pub name: &'static str,
    pub direction: &'static str,
}

const fn ltr(code: &'static str, name: &'static str) -> Language {
    Language {
        code,
        name,
        direction: "ltr",
    }
}

const fn rtl(code: &'static str, name: &'static str) -> Language {
    Language {
        code,
        name,
        direction: "rtl",
    }
}

pub const LANGUAGES: [Language; 20] = [
    ltr("en", "English"),
    ltr("zh-CN", "简体中文"),
    ltr("hi", "हिन्दी"),
    ltr("es", "Español"),
    ltr("fr", "Français"),
    rtl("ar", "العربية"),
    ltr("bn", "বাংলা"),
    ltr("ru", "Русский"),
    ltr("pt-BR", "Português"),
    rtl("ur", "اردو"),
    ltr("id", "Indonesia"),
    ltr("de", "Deutsch"),
    ltr("ja", "日本語"),
    ltr("sw", "Kiswahili"),
    ltr("te", "తెలుగు"),
    ltr("tr", "Türkçe"),
    ltr("ko", "한국어"),
    ltr("ta", "தமிழ்"),
    ltr("mr", "मराठी"),
    ltr("pa", "ਪੰਜਾਬੀ"),
];

pub fn find_language(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|language| language.code == code)
}

/// I18n context: holds the current locale and a setter that triggers re-render.
#[derive(Clone, PartialEq)]
pub struct I18nContext {
    pub locale: String,
    setter: Callback<String>,
}

impl I18nContext {
    pub fn new(locale: String, setter: Callback<String>) -> Self {
        Self { locale, setter }
    }

    pub fn set_locale(&self, lang: &str) {
        self.setter.emit(lang.to_string());
    }
}

/// Subscribes the calling component to locale changes, so its `t!` calls stay current.
#[hook]
pub fn use_i18n() -> I18nContext {
    use_context::<I18nContext>().expect("I18nContext must be provided by App")
}
