use heck::TitleCase;
use iced::{container, svg, Color, Column, Container, Length, Row, Svg, Text};

use bl3_save_edit_core::bl3_item::{Bl3Item, ItemFlags, ItemRarity, ItemType, WeaponType};
use bl3_save_edit_core::resources::{localized_generic_balance_name, localized_item_for};

use crate::bl3_ui::InteractionMessage;
use crate::i18n::tr;
use crate::resources::fonts::{
    font_for_text, CJK_FONT, JETBRAINS_MONO, JETBRAINS_MONO_BOLD,
};
use crate::resources::svgs::{FAVORITE, JUNK};

pub fn item_type_label(item_type: ItemType) -> &'static str {
    match item_type {
        ItemType::Artifact => tr("Artifacts", "神器"),
        ItemType::ClassMod => tr("Class Mods", "职业模组"),
        ItemType::GrenadeMod => tr("Grenade Mods", "手雷"),
        ItemType::Shield => tr("Shields", "护盾"),
        ItemType::Weapon => tr("Weapons", "武器"),
        ItemType::Other => tr("Others", "其他"),
    }
}

fn rarity_label(rarity: &ItemRarity) -> &'static str {
    match rarity {
        ItemRarity::Common => tr("Common", "普通"),
        ItemRarity::Uncommon => tr("Uncommon", "罕见"),
        ItemRarity::Rare => tr("Rare", "稀有"),
        ItemRarity::VeryRare => tr("Very Rare", "史诗"),
        ItemRarity::Legendary => tr("Legendary", "传奇"),
        ItemRarity::NamedWeapon => tr("Unique Weapon", "独特"),
        ItemRarity::Unknown => tr("Unknown", "未知"),
    }
}

fn weapon_type_label(weapon_type: &WeaponType) -> &'static str {
    match weapon_type {
        WeaponType::Pistol => tr("Pistol", "手枪"),
        WeaponType::Shotgun => tr("Shotgun", "霰弹枪"),
        WeaponType::Smg => tr("SMG", "冲锋枪"),
        WeaponType::Ar => tr("Assault Rifle", "突击步枪"),
        WeaponType::Sniper => tr("Sniper", "狙击枪"),
        WeaponType::Heavy => tr("Heavy", "重型武器"),
    }
}

fn manufacturer_label(short_ident: &str) -> Option<&'static str> {
    match short_ident.to_lowercase().as_str() {
        "anshin" => Some(tr("Anshin", "安欣")),
        "atlas" => Some(tr("Atlas", "阿特拉斯")),
        "cov" => Some(tr("CoV", "秘藏之子")),
        "dahl" => Some(tr("Dahl", "达尔")),
        "eridian" => Some(tr("Eridian", "伊瑞德")),
        "hyperion" => Some(tr("Hyperion", "亥伯龙")),
        "jakobs" => Some(tr("Jakobs", "雅各布斯")),
        "maliwan" => Some(tr("Maliwan", "马里旺")),
        "pangolin" => Some(tr("Pangolin", "穿山甲")),
        "tediore" => Some(tr("Tediore", "泰迪尔")),
        "torgue" => Some(tr("Torgue", "托格")),
        "vladof" => Some(tr("Vladof", "弗拉多夫")),
        "class mod" => Some(tr("Class Mod", "职业模组")),
        _ => None,
    }
}

pub fn view(item: &Bl3Item) -> Column<InteractionMessage> {
    let balance_part = item.balance_part();
    let localization = localized_item_for(item);

    let label = balance_part.name.clone().unwrap_or_else(|| {
        balance_part
            .short_ident
            .clone()
            .unwrap_or_else(|| balance_part.ident.clone())
    });

    let generic_zh_name = if localization.is_none() {
        balance_part
            .name
            .as_deref()
            .and_then(localized_generic_balance_name)
    } else {
        None
    };

    let mut title = Column::new().spacing(2);

    if let Some(zh_name) = localization
        .map(|l| l.zh_name.trim())
        .filter(|zh_name| !zh_name.is_empty())
    {
        title = title
            .push(
                Text::new(zh_name)
                    .font(CJK_FONT)
                    .size(20)
                    .color(Color::from_rgb8(224, 224, 224)),
            )
            .push(
                Text::new(&label)
                    .font(JETBRAINS_MONO)
                    .size(13)
                    .color(Color::from_rgb8(140, 140, 140)),
            );
    } else if let Some(zh_name) = generic_zh_name {
        title = title
            .push(
                Text::new(zh_name)
                    .font(CJK_FONT)
                    .size(20)
                    .color(Color::from_rgb8(224, 224, 224)),
            )
            .push(
                Text::new(&label)
                    .font(JETBRAINS_MONO)
                    .size(13)
                    .color(Color::from_rgb8(140, 140, 140)),
            );
    } else {
        title = title.push(
            Text::new(&label)
                .font(JETBRAINS_MONO_BOLD)
                .size(18)
                .color(Color::from_rgb8(224, 224, 224)),
        );
    }

    let mut tags_row = Row::new()
        .push(
            Container::new(
                Text::new(format!("{} {}", tr("Level", "等级"), item.level()))
                    .font(font_for_text(tr("Level", "等级"), JETBRAINS_MONO))
                    .size(15),
            )
            .padding(5)
            .style(ItemInfoStyle),
        )
        .width(Length::Fill)
        .spacing(10);

    if let Some(mut manufacturer_short) = item.manufacturer_part().short_ident.clone() {
        let (manufacturer_label, manufacturer_font) = match manufacturer_label(&manufacturer_short) {
            Some(label) => (label.to_owned(), font_for_text(label, JETBRAINS_MONO)),
            None => {
                if manufacturer_short != "CoV" && manufacturer_short != "Class Mod" {
                    manufacturer_short = manufacturer_short.to_title_case();
                }
                (manufacturer_short, JETBRAINS_MONO)
            }
        };

        tags_row = tags_row.push(
            Container::new(
                Text::new(manufacturer_label)
                    .font(manufacturer_font)
                    .size(15),
            )
            .padding(5)
            .style(ItemInfoStyle),
        )
    }

    if let Some(item_parts) = &item.item_parts {
        if item.item_type == ItemType::Weapon {
            if let Some(weapon_type) = &item_parts.weapon_type {
                tags_row = tags_row.push(
                    Container::new(
                        Text::new(weapon_type_label(weapon_type))
                            .font(font_for_text(
                                weapon_type_label(weapon_type),
                                JETBRAINS_MONO,
                            ))
                            .size(15),
                    )
                    .padding(5)
                    .style(ItemInfoStyle),
                )
            }
        }

        if item_parts.rarity != ItemRarity::Unknown {
            tags_row = tags_row.push(
                Container::new(
                    Text::new(rarity_label(&item_parts.rarity))
                        .font(font_for_text(
                            rarity_label(&item_parts.rarity),
                            JETBRAINS_MONO,
                        ))
                        .size(15),
                )
                .padding(5)
                .style(ItemRarityStyle {
                    rarity: item_parts.rarity.clone(),
                }),
            );
        }
    }

    if let Some(flags) = item.flags {
        let fav_or_trash = if flags.contains(ItemFlags::FAVORITE) {
            let favorite_icon_handle = svg::Handle::from_memory(FAVORITE);

            let favorite_icon = Svg::new(favorite_icon_handle)
                .height(Length::Units(14))
                .width(Length::Units(14));

            Some((
                favorite_icon,
                FavoriteJunkStyle::Favorite(ItemFavoriteStyle),
            ))
        } else if flags.contains(ItemFlags::JUNK) {
            let junk_icon_handle = svg::Handle::from_memory(JUNK);

            let junk_icon = Svg::new(junk_icon_handle)
                .height(Length::Units(15))
                .width(Length::Units(15));

            Some((junk_icon, FavoriteJunkStyle::Junk(ItemJunkStyle)))
        } else {
            None
        };

        if let Some((icon, style)) = fav_or_trash {
            let mut icon_content = Container::new(icon).height(Length::Units(25)).padding(5);

            match style {
                FavoriteJunkStyle::Favorite(s) => icon_content = icon_content.style(s),
                FavoriteJunkStyle::Junk(s) => icon_content = icon_content.style(s),
            }

            tags_row = tags_row.push(icon_content)
        }
    }

    Column::new()
        .push(title)
        .push(tags_row)
        .spacing(10)
}

pub struct ItemInfoStyle;

impl container::StyleSheet for ItemInfoStyle {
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

pub enum FavoriteJunkStyle {
    Favorite(ItemFavoriteStyle),
    Junk(ItemJunkStyle),
}

pub struct ItemFavoriteStyle;

impl container::StyleSheet for ItemFavoriteStyle {
    fn style(&self) -> container::Style {
        container::Style {
            text_color: Some(Color::from_rgb8(19, 232, 240)),
            background: Some(Color::from_rgb8(29, 53, 54).into()),
            border_radius: 3.0,
            border_width: 1.0,
            border_color: Color::from_rgb8(36, 60, 61),
        }
    }
}

pub struct ItemJunkStyle;

impl container::StyleSheet for ItemJunkStyle {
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

pub struct ItemRarityStyle {
    rarity: ItemRarity,
}

impl container::StyleSheet for ItemRarityStyle {
    fn style(&self) -> container::Style {
        let (text_color, background, border_color) = match self.rarity {
            ItemRarity::Common => (
                Color::from_rgb8(242, 233, 218),
                Color::from_rgb8(54, 51, 48),
                Color::from_rgb8(61, 59, 55),
            ),
            ItemRarity::Uncommon => (
                Color::from_rgb8(172, 240, 149),
                Color::from_rgb8(35, 54, 29),
                Color::from_rgb8(42, 61, 36),
            ),
            ItemRarity::Rare => (
                Color::from_rgb8(149, 202, 240),
                Color::from_rgb8(29, 44, 54),
                Color::from_rgb8(36, 51, 61),
            ),
            ItemRarity::VeryRare => (
                Color::from_rgb8(208, 149, 240),
                Color::from_rgb8(45, 29, 54),
                Color::from_rgb8(52, 36, 61),
            ),
            ItemRarity::Legendary => (
                Color::from_rgb8(240, 213, 149),
                Color::from_rgb8(54, 47, 29),
                Color::from_rgb8(61, 54, 36),
            ),
            ItemRarity::NamedWeapon => (
                Color::from_rgb8(149, 240, 223),
                Color::from_rgb8(29, 54, 49),
                Color::from_rgb8(36, 61, 57),
            ),
            ItemRarity::Unknown => Default::default(),
        };

        container::Style {
            text_color: Some(text_color),
            background: Some(background.into()),
            border_radius: 3.0,
            border_width: 1.0,
            border_color,
        }
    }
}
