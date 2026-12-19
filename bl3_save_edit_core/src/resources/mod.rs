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

static ZH_LOCALIZATION_ENABLED: AtomicBool = AtomicBool::new(true);

/// Enables or disables Chinese item localization. Controlled by the UI language setting.
pub fn set_zh_localization_enabled(enabled: bool) {
    ZH_LOCALIZATION_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn zh_localization_enabled() -> bool {
    ZH_LOCALIZATION_ENABLED.load(Ordering::Relaxed)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zh_localization_covers_all_lootlemon_items() {
        assert_eq!(ITEM_LOCALIZATION_ZH.len(), 535);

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
}
