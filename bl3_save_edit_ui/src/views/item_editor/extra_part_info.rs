use iced::{container, Color, Column, Text};

use bl3_save_edit_core::resources::{localized_part, ResourcePartInfo};

use crate::bl3_ui::InteractionMessage;
use crate::i18n::is_chinese;
use crate::resources::fonts::{CJK_FONT, JETBRAINS_MONO, JETBRAINS_MONO_LIGHT_ITALIC};
use crate::widgets::text_margin::TextMargin;

/// Returns the Chinese part name when localization is active and available.
pub fn localized_part_name(part_name: &str) -> Option<&'static str> {
    if !is_chinese() {
        return None;
    }

    localized_part(part_name).and_then(|p| {
        let name = p.zh_name.trim();

        if !name.is_empty() {
            Some(name)
        } else {
            let info = p.zh_info.trim();

            if !info.is_empty() {
                Some(info)
            } else {
                None
            }
        }
    })
}

pub fn add_extra_part_info<'a>(
    part_contents_col: Column<'a, InteractionMessage>,
    part_name: &'a str,
    part_info: &'a ResourcePartInfo,
) -> Column<'a, InteractionMessage> {
    let mut part_contents_col = part_contents_col;

    if is_chinese() {
        if let Some(localized) = localized_part(part_name) {
            let zh_name = localized.zh_name.trim();
            let zh_info = localized.zh_info.trim();

            if !zh_name.is_empty() {
                part_contents_col = part_contents_col
                    .push(
                        Text::new(zh_name)
                            .font(CJK_FONT)
                            .size(16)
                            .color(Color::from_rgb8(240, 240, 240)),
                    )
                    .push(
                        Text::new(part_name)
                            .font(JETBRAINS_MONO)
                            .size(12)
                            .color(Color::from_rgb8(130, 130, 130)),
                    );

                if !zh_info.is_empty() {
                    part_contents_col = part_contents_col.push(
                        Text::new(zh_info)
                            .font(CJK_FONT)
                            .size(15)
                            .color(Color::from_rgb8(190, 190, 190)),
                    );
                }

                return part_contents_col.spacing(6);
            } else if !zh_info.is_empty() {
                part_contents_col = part_contents_col
                    .push(
                        Text::new(part_name)
                            .font(JETBRAINS_MONO)
                            .size(12)
                            .color(Color::from_rgb8(130, 130, 130)),
                    )
                    .push(
                        Text::new(zh_info)
                            .font(CJK_FONT)
                            .size(16)
                            .color(Color::from_rgb8(230, 230, 230)),
                    );

                return part_contents_col.spacing(6);
            }
        }
    }

    if let Some(effects) = &part_info.effects {
        part_contents_col = part_contents_col.push(
            TextMargin::new(effects, 1)
                .0
                .font(JETBRAINS_MONO_LIGHT_ITALIC)
                .color(Color::from_rgb8(180, 180, 180))
                .size(16),
        );
    }

    let mut positives_negatives = Vec::new();

    if let Some(positives) = &part_info.positives {
        positives
            .split(", ")
            .for_each(|p| positives_negatives.push(p));
    }

    if let Some(negatives) = &part_info.negatives {
        negatives
            .split(", ")
            .for_each(|n| positives_negatives.push(n));
    }

    let positives_negatives = positives_negatives.join(", ");

    if !positives_negatives.is_empty() {
        part_contents_col = part_contents_col.push(
            TextMargin::new(positives_negatives, 1)
                .0
                .font(JETBRAINS_MONO_LIGHT_ITALIC)
                .color(Color::from_rgb8(180, 180, 180))
                .size(16),
        );
    }

    part_contents_col
}

struct PartInfoEffectStyle;

impl container::StyleSheet for PartInfoEffectStyle {
    fn style(&self) -> container::Style {
        container::Style {
            text_color: Some(Color::from_rgb8(224, 224, 224)),
            background: Some(Color::from_rgb8(38, 38, 38).into()),
            border_radius: 3.0,
            border_width: 1.0,
            border_color: Color::from_rgb8(46, 46, 46),
        }
    }
}

struct PartInfoPositiveStyle;

impl container::StyleSheet for PartInfoPositiveStyle {
    fn style(&self) -> container::Style {
        container::Style {
            text_color: Some(Color::from_rgb8(149, 240, 171)),
            background: Some(Color::from_rgb8(29, 54, 39).into()),
            border_radius: 3.0,
            border_width: 1.0,
            border_color: Color::from_rgb8(36, 61, 46),
        }
    }
}

struct PartInfoNegativeStyle;

impl container::StyleSheet for PartInfoNegativeStyle {
    fn style(&self) -> container::Style {
        container::Style {
            text_color: Some(Color::from_rgb8(240, 149, 149)),
            background: Some(Color::from_rgb8(54, 29, 29).into()),
            border_radius: 3.0,
            border_width: 1.0,
            border_color: Color::from_rgb8(61, 36, 36),
        }
    }
}
