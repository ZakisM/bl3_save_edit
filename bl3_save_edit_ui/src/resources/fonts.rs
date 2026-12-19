use iced::Font;

pub const JETBRAINS_MONO: Font = Font::External {
    name: "Jetbrains Mono",
    bytes: include_bytes!("../../resources/font/JetBrainsMono-Regular.ttf"),
};

pub const JETBRAINS_MONO_BOLD: Font = Font::External {
    name: "Jetbrains Mono Bold",
    bytes: include_bytes!("../../resources/font/JetBrainsMono-Bold.ttf"),
};

pub const JETBRAINS_MONO_NL_EXTRA_BOLD_ITALIC: Font = Font::External {
    name: "Jetbrains Mono NL Extra Bold Italic",
    bytes: include_bytes!("../../resources/font/JetBrainsMonoNL-ExtraBoldItalic.ttf"),
};

pub const JETBRAINS_MONO_LIGHT_ITALIC: Font = Font::External {
    name: "Jetbrains Mono Light Italic",
    bytes: include_bytes!("../../resources/font/JetBrainsMono-LightItalic.ttf"),
};

/// Subset of Lxgw WenKai Mono (OFL) covering all Chinese characters used by the item
/// localization data and Chinese UI labels. The font name was changed because the
/// original font uses Reserved Font Names.
pub const CJK_FONT: Font = Font::External {
    name: "BL3SaveEditorCJK",
    bytes: include_bytes!("../../resources/font/BL3SaveEditorCJK-Regular.ttf"),
};

/// Returns true when the text contains characters that JetBrains Mono cannot render.
pub fn contains_cjk(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c as u32,
            0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
    })
}

/// Picks the CJK font when the text contains CJK characters, otherwise the provided font.
pub fn font_for_text(text: &str, fallback: Font) -> Font {
    if contains_cjk(text) {
        CJK_FONT
    } else {
        fallback
    }
}
