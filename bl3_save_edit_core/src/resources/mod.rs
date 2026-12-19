use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

use once_cell::sync::Lazy;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use rayon::prelude::ParallelSliceMut;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use tracing::info;

use crate::bl3_item::{BalancePart, Bl3Item, InvDataPart, ManufacturerPart};
use crate::models::inventory_serial_db::InventorySerialDb;

type InventoryPartsAll = HashMap<String, ResourceItem>;
type InventorySerialDbCategorizedParts = HashMap<String, Vec<ResourceCategorizedParts>>;

pub const INVENTORY_SERIAL_DB_JSON_COMPRESSED: &[u8] =
    include_bytes!("../../resources/INVENTORY_SERIAL_DB.json.sz");

const INVENTORY_PARTS_ALL_CATEGORIZED_RON_COMPRESSED: &[u8] =
    include_bytes!("../../resources/INVENTORY_PARTS_ALL_CATEGORIZED.ron.sz");

const INVENTORY_SERIAL_DB_PARTS_CATEGORIZED_RON_COMPRESSED: &[u8] =
    include_bytes!("../../resources/INVENTORY_SERIAL_DB_PARTS_CATEGORIZED.ron.sz");

const INVENTORY_BALANCE_PARTS_COMPRESSED: &[u8] =
    include_bytes!("../../resources/INVENTORY_BALANCE_PARTS.ron.sz");

const INVENTORY_INV_DATA_COMPRESSED: &[u8] =
    include_bytes!("../../resources/INVENTORY_INV_DATA_PARTS.ron.sz");

const INVENTORY_MANUFACTURER_PARTS_COMPRESSED: &[u8] =
    include_bytes!("../../resources/INVENTORY_MANUFACTURER_PARTS.ron.sz");

const LOOTLEMON_ITEMS_COMPRESSED: &[u8] = include_bytes!("../../resources/LOOTLEMON_ITEMS.ron.sz");

const ITEM_LOCALIZATION_ZH_COMPRESSED: &[u8] =
    include_bytes!("../../resources/ITEM_LOCALIZATION_ZH.ron.sz");

const PART_LOCALIZATION_ZH_COMPRESSED: &[u8] =
    include_bytes!("../../resources/PART_LOCALIZATION_ZH.ron.sz");

const COSMETIC_NAMES_ZH_COMPRESSED: &[u8] =
    include_bytes!("../../resources/COSMETIC_NAMES_ZH.ron.sz");

pub static INVENTORY_SERIAL_DB: Lazy<InventorySerialDb> =
    Lazy::new(|| InventorySerialDb::load().expect("failed to load inventory serial db"));

pub static INVENTORY_PARTS_ALL_CATEGORIZED: Lazy<InventoryPartsAll> =
    Lazy::new(|| load_compressed_data(INVENTORY_PARTS_ALL_CATEGORIZED_RON_COMPRESSED));

pub static INVENTORY_SERIAL_DB_PARTS_CATEGORIZED: Lazy<InventorySerialDbCategorizedParts> =
    Lazy::new(|| load_compressed_data(INVENTORY_SERIAL_DB_PARTS_CATEGORIZED_RON_COMPRESSED));

pub static INVENTORY_BALANCE_PARTS: Lazy<Vec<BalancePart>> =
    Lazy::new(|| load_compressed_data(INVENTORY_BALANCE_PARTS_COMPRESSED));

pub static INVENTORY_INV_DATA_PARTS: Lazy<Vec<InvDataPart>> =
    Lazy::new(|| load_compressed_data(INVENTORY_INV_DATA_COMPRESSED));

pub static INVENTORY_MANUFACTURER_PARTS: Lazy<Vec<ManufacturerPart>> =
    Lazy::new(|| load_compressed_data(INVENTORY_MANUFACTURER_PARTS_COMPRESSED));

pub static LOOTLEMON_ITEMS: Lazy<Vec<LootlemonItem>> = Lazy::new(|| {
    let items = load_compressed_data::<Vec<LootlemonItemRaw>>(LOOTLEMON_ITEMS_COMPRESSED);

    let start_time = std::time::Instant::now();

    let mut lootlemon_items = items
        .into_par_iter()
        .map(|i| LootlemonItem {
            item: Bl3Item::from_serial_base64(&i.serial).expect("Failed to read Lootlemon Item"),
            link: i.link,
        })
        .collect::<Vec<_>>();

    lootlemon_items.par_sort_by_key(|i| i.item.balance_part().name.to_owned());

    if let Some(end_time) = std::time::Instant::now().checked_duration_since(start_time) {
        info!(
            "Read {} Lootlemon items in {} milliseconds",
            lootlemon_items.len(),
            end_time.as_millis()
        );
    }

    lootlemon_items
});

pub static ITEM_LOCALIZATION_ZH: Lazy<Vec<LocalizedItem>> =
    Lazy::new(|| load_compressed_data(ITEM_LOCALIZATION_ZH_COMPRESSED));

static ITEM_LOCALIZATION_ZH_INDEX: Lazy<HashMap<String, Vec<usize>>> = Lazy::new(|| {
    let mut index: HashMap<String, Vec<usize>> = HashMap::new();

    for (idx, item) in ITEM_LOCALIZATION_ZH.iter().enumerate() {
        index.entry(item.balance.to_lowercase()).or_default().push(idx);
    }

    index
});

pub static PART_LOCALIZATION_ZH: Lazy<Vec<LocalizedPart>> =
    Lazy::new(|| load_compressed_data(PART_LOCALIZATION_ZH_COMPRESSED));

static PART_LOCALIZATION_ZH_INDEX: Lazy<HashMap<String, usize>> = Lazy::new(|| {
    let mut index: HashMap<String, usize> = HashMap::new();

    for (idx, part) in PART_LOCALIZATION_ZH.iter().enumerate() {
        index.entry(part.part.to_lowercase()).or_insert(idx);
    }

    index
});

pub static COSMETIC_NAMES_ZH: Lazy<Vec<LocalizedCosmetic>> =
    Lazy::new(|| load_compressed_data(COSMETIC_NAMES_ZH_COMPRESSED));

static COSMETIC_NAMES_ZH_INDEX: Lazy<HashMap<String, usize>> = Lazy::new(|| {
    let mut index: HashMap<String, usize> = HashMap::new();

    for (idx, cosmetic) in COSMETIC_NAMES_ZH.iter().enumerate() {
        index.entry(cosmetic.name.clone()).or_insert(idx);
    }

    index
});

static ZH_LOCALIZATION_ENABLED: AtomicBool = AtomicBool::new(true);

/// Enables or disables Chinese item localization. Controlled by the UI language setting.
pub fn set_zh_localization_enabled(enabled: bool) {
    ZH_LOCALIZATION_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn zh_localization_enabled() -> bool {
    ZH_LOCALIZATION_ENABLED.load(Ordering::Relaxed)
}

/// Returns the Chinese name/description for a part (matched by its short ident).
pub fn localized_part(part_name: &str) -> Option<&'static LocalizedPart> {
    if !zh_localization_enabled() {
        return None;
    }

    let trimmed = part_name.trim();
    let short = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let key = short.to_lowercase();

    PART_LOCALIZATION_ZH_INDEX
        .get(&key)
        .or_else(|| {
            key.rsplit_once('.')
                .and_then(|(_, last)| PART_LOCALIZATION_ZH_INDEX.get(last))
        })
        .map(|idx| &PART_LOCALIZATION_ZH[*idx])
}

/// Returns the official Chinese name for a cosmetic (character head/skin, ECHO theme, emote,
/// room decoration, weapon skin/trinket, ...) matched by its English in-game name.
pub fn localized_cosmetic_name(name: &str) -> Option<&'static str> {
    if !zh_localization_enabled() {
        return None;
    }

    COSMETIC_NAMES_ZH_INDEX
        .get(name)
        .map(|idx| COSMETIC_NAMES_ZH[*idx].zh_name.as_str())
}

fn zh_rarity_word(rarity: &str) -> Option<&'static str> {
    match rarity {
        "White" => Some("普通"),
        "Green" => Some("罕见"),
        "Blue" => Some("稀有"),
        "Purple" => Some("史诗"),
        "Legendary" => Some("传奇"),
        _ => None,
    }
}

fn zh_manufacturer_word(manufacturer: &str) -> Option<&'static str> {
    match manufacturer {
        "Anshin" => Some("安欣"),
        "Atlas" => Some("阿特拉斯"),
        "COV" | "CoV" => Some("秘藏之子"),
        "Dahl" => Some("达尔"),
        "Eridian" => Some("伊瑞德"),
        "Hyperion" => Some("亥伯龙"),
        "Jakobs" => Some("雅各布斯"),
        "Maliwan" => Some("马里旺"),
        "Pangolin" => Some("穿山甲"),
        "Tediore" => Some("泰迪尔"),
        "Torgue" => Some("托格"),
        "Vladof" => Some("弗拉多夫"),
        _ => None,
    }
}

fn zh_class_word(class: &str) -> Option<&'static str> {
    match class {
        "Beastmaster" => Some("兽王"),
        "Gunner" => Some("枪手"),
        "Operative" => Some("特工"),
        "Siren" => Some("魔女"),
        _ => None,
    }
}

fn zh_weapon_type_word(weapon_type: &str) -> Option<&'static str> {
    match weapon_type {
        "Pistol" => Some("手枪"),
        "SMG" => Some("冲锋枪"),
        "Shotgun" => Some("霰弹枪"),
        "Sniper Rifle" => Some("狙击步枪"),
        "AR" | "Assault Rifle" => Some("突击步枪"),
        "Heavy Weapon" => Some("重型武器"),
        _ => None,
    }
}

/// Translates the generic balance names that are not tied to a single named item, for
/// example "Legendary Artifact", "Operative Purple COM" or "Blue Dahl Pistol".
pub fn translate_generic_balance_name(name: &str) -> Option<String> {
    let name = name.trim();

    // Artifacts: "Legendary Artifact"
    if let Some(rarity) = name.strip_suffix(" Artifact") {
        if let Some(r) = zh_rarity_word(rarity) {
            return Some(format!("{}神器", r));
        }
    }

    // Class mods: "Operative Legendary COM" / "Gunner (Designer's Cut) Purple COM"
    if let Some(rest) = name.strip_suffix(" COM") {
        if let Some((class_part, rarity)) = rest.rsplit_once(' ') {
            if let Some(r) = zh_rarity_word(rarity) {
                let (class_name, designer_cut) =
                    if let Some(c) = class_part.strip_suffix(" (Designer's Cut)") {
                        (c, true)
                    } else {
                        (class_part, false)
                    };

                if let Some(c) = zh_class_word(class_name) {
                    return Some(if designer_cut {
                        format!("{}（导演剪辑版）{}职业模组", c, r)
                    } else {
                        format!("{}{}职业模组", c, r)
                    });
                }
            }
        }
    }

    let tokens = name.split_whitespace().collect::<Vec<_>>();

    // Generic shields and grenades: "Anshin Blue Shield" / "Atlas Purple Grenade"
    if tokens.len() == 3 {
        if let (Some(m), Some(r), Some(t)) = (
            zh_manufacturer_word(tokens[0]),
            zh_rarity_word(tokens[1]),
            match tokens[2] {
                "Shield" => Some("护盾"),
                "Grenade" => Some("手雷"),
                _ => None,
            },
        ) {
            return Some(format!("{}{}{}", m, r, t));
        }
    }

    // Generic weapons: "[Rarity] [E-Tech] Manufacturer Type"
    if tokens.len() >= 3 {
        if let Some(r) = zh_rarity_word(tokens[0]) {
            let mut idx = 1;
            let mut etech = "";

            if tokens.get(idx) == Some(&"E-Tech") {
                etech = "外星科技";
                idx += 1;
            }

            if let (Some(m), Some(wt)) = (
                tokens.get(idx).and_then(|m| zh_manufacturer_word(m)),
                tokens
                    .get(idx + 1..)
                    .and_then(|rest| zh_weapon_type_word(&rest.join(" "))),
            ) {
                return Some(format!("{}{}{}{}", r, etech, m, wt));
            }
        }
    }

    None
}

/// Returns a Chinese name for generic (non-unique) balance names when localization is on.
pub fn localized_generic_balance_name(name: &str) -> Option<String> {
    if !zh_localization_enabled() {
        return None;
    }

    translate_generic_balance_name(name)
}

/// Returns the localized entry for a balance short ident. When multiple items share the
/// same balance (for example epic class mods), the first entry is returned.
pub fn localized_item_for_balance_short(short_ident: &str) -> Option<&'static LocalizedItem> {
    if !zh_localization_enabled() {
        return None;
    }

    ITEM_LOCALIZATION_ZH_INDEX
        .get(&short_ident.to_lowercase())
        .and_then(|idxs| idxs.first())
        .map(|idx| &ITEM_LOCALIZATION_ZH[*idx])
}

/// Only returns a localized name when the balance short ident maps to exactly one item.
pub fn localized_balance_name(short_ident: &str) -> Option<String> {
    if !zh_localization_enabled() {
        return None;
    }

    let idxs = ITEM_LOCALIZATION_ZH_INDEX.get(&short_ident.to_lowercase())?;

    if idxs.len() != 1 {
        return None;
    }

    let name = ITEM_LOCALIZATION_ZH[idxs[0]].zh_name.trim();

    if name.is_empty() {
        None
    } else {
        Some(name.to_owned())
    }
}

/// Finds the best localized entry for an item. Items sharing a balance are disambiguated
/// by matching their distinguishing parts (signature) against the item's parts.
pub fn localized_item_for(item: &Bl3Item) -> Option<&'static LocalizedItem> {
    if !zh_localization_enabled() {
        return None;
    }

    let short_ident = item.balance_part().short_ident.as_ref()?;

    let idxs = ITEM_LOCALIZATION_ZH_INDEX.get(&short_ident.to_lowercase())?;

    if idxs.len() == 1 {
        return Some(&ITEM_LOCALIZATION_ZH[idxs[0]]);
    }

    let mut parts: HashSet<&str> = HashSet::new();

    if let Some(item_parts) = &item.item_parts {
        for part in item_parts.parts() {
            if let Some(short) = &part.short_ident {
                parts.insert(short.as_str());
            }
        }

        for part in item_parts.generic_parts() {
            if let Some(short) = &part.short_ident {
                parts.insert(short.as_str());
            }
        }
    }

    let mut best: Option<(usize, &'static LocalizedItem)> = None;

    for &idx in idxs {
        let candidate = &ITEM_LOCALIZATION_ZH[idx];

        let score = candidate
            .signature
            .iter()
            .filter(|sig| parts.contains(sig.as_str()))
            .count();

        if best.map(|(best_score, _)| score > best_score).unwrap_or(true) {
            best = Some((score, candidate));
        }
    }

    best.map(|(_, candidate)| candidate)
}

pub fn load_compressed_data<T: DeserializeOwned>(input: &'static [u8]) -> T {
    let mut rdr = snap::read::FrameDecoder::new(input);

    ron::de::from_reader(&mut rdr).expect("failed to read compressed data")
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct ResourceItem {
    pub manufacturer: String,
    pub rarity: String,
    pub inventory_categorized_parts: Vec<ResourceCategorizedParts>,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct ResourceCategorizedParts {
    pub category: String,
    pub parts: Vec<ResourcePart>,
}

#[derive(Debug, Default, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Deserialize)]
pub struct ResourcePart {
    pub name: String,
    pub min_parts: u8,
    pub max_parts: u8,
    pub dependencies: Option<Vec<String>>,
    pub excluders: Option<Vec<String>>,
    pub info: ResourcePartInfo,
}

#[derive(Debug, Default, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Deserialize)]
pub struct ResourcePartInfo {
    pub positives: Option<String>,
    pub negatives: Option<String>,
    pub effects: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LootlemonItemRaw {
    pub serial: String,
    pub link: String,
}

#[derive(Debug, Default, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct LootlemonItem {
    pub item: Bl3Item,
    pub link: String,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct LocalizedItem {
    pub balance: String,
    pub signature: Vec<String>,
    pub zh_name: String,
    pub en_name: String,
    pub rarity: String,
    pub category: String,
    pub item_type: String,
    pub manufacturer: String,
    pub content: String,
    pub elements: String,
    pub red_text: String,
    pub effect: String,
    pub drops: String,
    pub skills: String,
    pub notes: String,
    pub link: String,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct LocalizedPart {
    pub part: String,
    pub zh_name: String,
    pub zh_info: String,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct LocalizedCosmetic {
    pub name: String,
    pub zh_name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zh_localization_covers_all_lootlemon_items() {
        assert_eq!(ITEM_LOCALIZATION_ZH.len(), 535 + 43);

        let mut named = 0;

        for item in LOOTLEMON_ITEMS.iter() {
            let localized = localized_item_for(&item.item).unwrap_or_else(|| {
                panic!(
                    "no localization for {}",
                    item.item.balance_part().ident
                )
            });

            if !localized.zh_name.trim().is_empty() {
                named += 1;
            }
        }

        assert_eq!(named, 525, "10 items have no Chinese name in the source table");
    }

    #[test]
    fn test_zh_localization_disambiguates_shared_balances() {
        let mut localized_names = Vec::new();

        for item in LOOTLEMON_ITEMS.iter() {
            if item.item.balance_part().short_ident.as_deref()
                == Some("InvBalD_ClassMod_Operative_04_VeryRare")
            {
                let localized = localized_item_for(&item.item).unwrap();

                assert!(!localized.zh_name.trim().is_empty());

                localized_names.push(localized.en_name.clone());
            }
        }

        localized_names.sort();
        localized_names.dedup();

        assert_eq!(localized_names.len(), 10);
    }

    #[test]
    fn test_part_localization_lookup() {
        let shield_part = localized_part("Part_Shield_Aug_Turtle").unwrap();
        assert_eq!(shield_part.zh_name, "龟盾");
        assert!(shield_part.zh_info.contains("护盾容量"));

        let stat_part = localized_part("ClassMod_Part_Stat_Primary_WeaponDamage").unwrap();
        assert!(stat_part.zh_info.contains("武器伤害"));

        let artifact_part = localized_part("Artifact_Part_Ability_AtomBalm").unwrap();
        assert!(artifact_part.zh_info.contains("原子香膏"));

        // Parts only present in the picker (no info row) are translated as well.
        assert_eq!(
            localized_part("Part_AR_COV_Barrel_01").unwrap().zh_name,
            "秘藏之子突击步枪枪管 01"
        );
        assert_eq!(
            localized_part("CM_Part_Skill_GUN_DLCSkill_1").unwrap().zh_name,
            "枪手DLC 技能 1"
        );
        assert_eq!(
            localized_part("/Game/PatchDLC/Ixora/Gear/Artifacts/_Design/_Unique/MysteriousAmulet/Artifact_Part_Ability_MysteriousAmulet")
                .unwrap()
                .zh_name,
            "神秘护符"
        );

        assert_eq!(PART_LOCALIZATION_ZH.len(), 3376);
    }

    #[test]
    fn test_extra_item_localization() {
        assert_eq!(ITEM_LOCALIZATION_ZH.len(), 535 + 43);

        assert_eq!(
            localized_balance_name("balance_ps_tor_tinytinagun_fixedparts").as_deref(),
            Some("缇恩缇娜")
        );
        assert_eq!(
            localized_balance_name("invbald_shield_slidekickfrozenheart").as_deref(),
            Some("冰冻雪鞋")
        );
        assert_eq!(
            localized_balance_name("invbald_artifact_companyman_atlas").as_deref(),
            Some("打工人（阿特拉斯）")
        );
        assert_eq!(
            localized_balance_name("invbald_gm_mogwai").as_deref(),
            Some("元素持续接触手雷")
        );
    }

    #[test]
    fn test_generic_balance_name_translation() {
        assert_eq!(
            translate_generic_balance_name("Legendary Artifact").as_deref(),
            Some("传奇神器")
        );
        assert_eq!(
            translate_generic_balance_name("Operative Legendary COM").as_deref(),
            Some("特工传奇职业模组")
        );
        assert_eq!(
            translate_generic_balance_name("Beastmaster (Designer's Cut) Purple COM").as_deref(),
            Some("兽王（导演剪辑版）史诗职业模组")
        );
        assert_eq!(
            translate_generic_balance_name("Anshin Blue Shield").as_deref(),
            Some("安欣稀有护盾")
        );
        assert_eq!(
            translate_generic_balance_name("Blue Dahl Pistol").as_deref(),
            Some("稀有达尔手枪")
        );
        assert_eq!(
            translate_generic_balance_name("Purple E-Tech Maliwan Shotgun").as_deref(),
            Some("史诗外星科技马里旺霰弹枪")
        );
        assert_eq!(translate_generic_balance_name("Pearl of Ineffable Knowledge"), None);
    }

    #[test]
    fn test_cosmetic_name_localization() {
        assert_eq!(COSMETIC_NAMES_ZH.len(), 535);

        assert_eq!(localized_cosmetic_name("4NU Bust"), Some("4NU半身"));
        assert_eq!(localized_cosmetic_name("Abyss4l"), Some("深渊之眼"));
        assert_eq!(localized_cosmetic_name("Amp Stamp"), Some("放大标记"));
        assert_eq!(localized_cosmetic_name("ECHO-3 Classic"), Some("ECHO-3经典"));
        assert_eq!(
            localized_cosmetic_name("Beastmaster Skin Default"),
            Some("兽王默认皮肤")
        );
        assert_eq!(localized_cosmetic_name("Moze"), Some("莫泽"));
        assert_eq!(localized_cosmetic_name("Bull Mozer"), Some("公牛莫泽尔"));
        assert_eq!(
            localized_cosmetic_name("FL4Kenstein's Monster"),
            Some("FL4K科学怪人")
        );
    }
}
