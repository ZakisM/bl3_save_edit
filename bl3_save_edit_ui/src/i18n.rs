use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

/// UI language. Stored in the config file using short codes so it stays readable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "zh-CN")]
    Chinese,
}

impl Default for Language {
    fn default() -> Self {
        Language::Chinese
    }
}

static LANGUAGE: AtomicU8 = AtomicU8::new(1);

pub fn language() -> Language {
    if LANGUAGE.load(Ordering::Relaxed) == 1 {
        Language::Chinese
    } else {
        Language::English
    }
}

pub fn set_language(language: Language) {
    LANGUAGE.store(
        if language == Language::Chinese { 1 } else { 0 },
        Ordering::Relaxed,
    );

    bl3_save_edit_core::resources::set_zh_localization_enabled(language == Language::Chinese);
}

pub fn is_chinese() -> bool {
    language() == Language::Chinese
}

/// Returns the Chinese text when the UI language is Chinese, otherwise the English text.
pub fn tr(en: &'static str, zh: &'static str) -> &'static str {
    if is_chinese() {
        zh
    } else {
        en
    }
}
