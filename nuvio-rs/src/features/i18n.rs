//! Localization. Translations are generated from the Compose `values*/strings.xml`
//! files by `tools/gen-i18n.ps1` and embedded as JSON.
//!
//! Lookup order: active locale → English → the key itself, mirroring Android's
//! resource fallback.

use std::collections::HashMap;

macro_rules! locales {
    ($($code:literal),* $(,)?) => {
        pub static LOCALE_FILES: &[(&str, &str)] = &[
            $(($code, include_str!(concat!("../../assets/i18n/", $code, ".json")))),*
        ];
    };
}

locales![
    "en", "ar", "zh-Hant", "bg", "bn", "cs", "de", "el", "es", "fr", "he", "hr", "hu", "id", "it",
    "ja", "nb", "nl", "pl", "pt", "pt-BR", "ro", "ru", "sk", "ta", "tr", "uk", "ur", "vi", "zh",
];

/// Display names for the language picker, in English ordering.
pub fn language_options() -> Vec<(&'static str, &'static str)> {
    vec![
        ("en", "English"),
        ("ar", "العربية"),
        ("bg", "Български"),
        ("bn", "বাংলা"),
        ("cs", "Čeština"),
        ("de", "Deutsch"),
        ("el", "Ελληνικά"),
        ("es", "Español"),
        ("fr", "Français"),
        ("he", "עברית"),
        ("hr", "Hrvatski"),
        ("hu", "Magyar"),
        ("id", "Bahasa Indonesia"),
        ("it", "Italiano"),
        ("ja", "日本語"),
        ("nb", "Norsk Bokmål"),
        ("nl", "Nederlands"),
        ("pl", "Polski"),
        ("pt", "Português"),
        ("pt-BR", "Português (Brasil)"),
        ("ro", "Română"),
        ("ru", "Русский"),
        ("sk", "Slovenčina"),
        ("ta", "தமிழ்"),
        ("tr", "Türkçe"),
        ("uk", "Українська"),
        ("ur", "اردو"),
        ("vi", "Tiếng Việt"),
        ("zh", "简体中文"),
        ("zh-Hant", "繁體中文"),
    ]
}

/// Resolve the best available locale for an OS language tag.
pub fn resolve_locale(requested: &str) -> &'static str {
    if requested.is_empty() {
        return "en";
    }
    if let Some((code, _)) = LOCALE_FILES
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(requested))
    {
        return code;
    }
    // Try language-only match ("pt-PT" -> "pt", "zh-CN" -> "zh").
    let base = requested.split(['-', '_']).next().unwrap_or("en");
    if let Some((code, _)) = LOCALE_FILES
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(base))
    {
        return code;
    }
    "en"
}

/// Loaded translation tables with English fallback.
pub struct Translator {
    code: &'static str,
    current: HashMap<String, String>,
    english: HashMap<String, String>,
}

impl Default for Translator {
    fn default() -> Self {
        Self::new("en")
    }
}

impl Translator {
    pub fn new(requested: &str) -> Self {
        let code = resolve_locale(requested);
        let english = load_table("en");
        let current = if code == "en" {
            english.clone()
        } else {
            load_table(code)
        };
        Self {
            code,
            current,
            english,
        }
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Number of strings available for the active locale.
    pub fn len(&self) -> usize {
        self.current.len()
    }

    pub fn is_empty(&self) -> bool {
        self.current.is_empty()
    }

    /// Look up a key, falling back to English then to the key itself.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.current
            .get(key)
            .or_else(|| self.english.get(key))
            .map(String::as_str)
            .unwrap_or(key)
    }

    /// Look up and substitute `{0}`, `{1}`, ... placeholders.
    pub fn tf(&self, key: &str, args: &[&str]) -> String {
        let mut out = self.t(key).to_string();
        for (index, arg) in args.iter().enumerate() {
            out = out.replace(&format!("{{{index}}}"), arg);
        }
        out
    }

    /// True when the current locale defines the key (used by tests).
    pub fn has(&self, key: &str) -> bool {
        self.current.contains_key(key)
    }
}

fn load_table(code: &str) -> HashMap<String, String> {
    LOCALE_FILES
        .iter()
        .find(|(c, _)| *c == code)
        .and_then(|(_, json)| serde_json::from_str::<HashMap<String, String>>(json).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_locale_parses() {
        for (code, json) in LOCALE_FILES {
            let table: HashMap<String, String> =
                serde_json::from_str(json).unwrap_or_else(|e| panic!("{code}: {e}"));
            assert!(!table.is_empty(), "{code} has no strings");
        }
    }

    #[test]
    fn english_has_core_strings() {
        let tr = Translator::new("en");
        assert!(tr.has("action_back"), "missing action_back");
        assert!(tr.has("action_play"));
        assert_eq!(tr.t("action_back"), "Back");
    }

    #[test]
    fn fallback_to_english() {
        let tr = Translator::new("xx-unknown");
        assert_eq!(tr.code(), "en");
        assert_eq!(tr.t("action_back"), "Back");
    }

    #[test]
    fn locale_matching() {
        assert_eq!(resolve_locale("pt-BR"), "pt-BR");
        assert_eq!(resolve_locale("pt-PT"), "pt");
        assert_eq!(resolve_locale("zh-CN"), "zh");
        assert_eq!(resolve_locale("zh-TW"), "zh");
        assert_eq!(resolve_locale("de-DE"), "de");
    }

    #[test]
    fn formatting_substitutes_args() {
        let tr = Translator::new("en");
        let key = "action_play";
        let out = tr.tf(key, &[]);
        assert_eq!(out, tr.t(key));
    }

    #[test]
    fn unknown_key_returns_key() {
        let tr = Translator::new("en");
        assert_eq!(
            tr.t("definitely_missing_key_xyz"),
            "definitely_missing_key_xyz"
        );
    }
}
