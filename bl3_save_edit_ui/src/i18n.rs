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

/// Translates labels that are stored in state structs (for example checkbox labels that are
/// created once at startup). Unknown labels are returned unchanged.
pub fn tr_label(en: &str) -> String {
    if !is_chinese() {
        return en.to_owned();
    }

    let zh = match en {
        "Grenade" => "手雷",
        "Shield" => "护盾",
        "Artifact" => "神器",
        "Class Mod" => "职业模组",
        "Pistol" => "手枪",
        "Shotgun" => "霰弹枪",
        "SMG" => "冲锋枪",
        "AR" => "突击步枪",
        "Sniper" => "狙击枪",
        "Heavy" => "重型",
        "Backpack" => "背包",
        "Bank" => "仓库",
        "Lost Loot" => "失物招领",
        "Weapon Slot 1" => "武器槽位 1",
        "Weapon Slot 2" => "武器槽位 2",
        "Weapon Slot 3" => "武器槽位 3",
        "Weapon Slot 4" => "武器槽位 4",
        "Head Skin" => "头部外观",
        "Character Skin" => "角色皮肤",
        "ECHO Theme" => "ECHO 主题",
        "Accuracy" => "精准度",
        "Action Skill Cooldown" => "主动技能冷却",
        "Critical Damage" => "暴击伤害",
        "Elemental Damage" => "元素伤害",
        "FFYL Duration" => "殊死一搏持续时间",
        "FFYL Movement Speed" => "殊死一搏移动速度",
        "Grenade Damage" => "手雷伤害",
        "Gun Damage" => "枪械伤害",
        "Gun Fire Rate" => "枪械射速",
        "Max Health" => "最大生命值",
        "Melee Damage" => "近战伤害",
        "Luck" => "幸运",
        "Recoil Reduction" => "后坐力减免",
        "Reload Speed" => "装填速度",
        "Shield Capacity" => "护盾容量",
        "Shield Recharge Delay" => "护盾充能延迟",
        "Shield Recharge Rate" => "护盾充能速率",
        "Vehicle Damage" => "载具伤害",
        "Unlock All Outrunner Chassis (Wheels)" => "解锁所有 Outrunner 底盘（车轮）",
        "Unlock All Outrunner Parts" => "解锁所有 Outrunner 配件",
        "Unlock All Outrunner Skins" => "解锁所有 Outrunner 皮肤",
        "Unlock All Jetbeast Chassis (Wheels)" => "解锁所有 Jetbeast 底盘（车轮）",
        "Unlock All Jetbeast Parts" => "解锁所有 Jetbeast 配件",
        "Unlock All Jetbeast Skins" => "解锁所有 Jetbeast 皮肤",
        "Unlock All Technical Chassis (Wheels)" => "解锁所有 Technical 底盘（车轮）",
        "Unlock All Technical Parts" => "解锁所有 Technical 配件",
        "Unlock All Technical Skins" => "解锁所有 Technical 皮肤",
        "Unlock All Cyclone Chassis (Wheels)" => "解锁所有 Cyclone 底盘（车轮）",
        "Unlock All Cyclone Parts" => "解锁所有 Cyclone 配件",
        "Unlock All Cyclone Skins" => "解锁所有 Cyclone 皮肤",
        "Unlock All Character Skins" => "解锁全部角色皮肤",
        "Unlock All Character Heads" => "解锁全部角色头部外观",
        "Unlock All Echo Themes" => "解锁全部 ECHO 主题",
        "Unlock All Emotes" => "解锁全部表情动作",
        "Unlock All Room Decorations" => "解锁全部房间装饰",
        "Unlock All Weapon Skins" => "解锁全部武器皮肤",
        "Unlock All Weapon Trinkets" => "解锁全部武器挂饰",
        "Unknown Parts" => "未知配件",
        "Anointment" => "受福",
        "Ability" => "能力",
        "Accessory" => "附件",
        "Alien Barrel" => "外星枪管",
        "Augment" => "强化",
        "Barrel" => "枪管",
        "Barrel Accessory" => "枪管附件",
        "Barrel Accessory 2" => "枪管附件 2",
        "Behavior" => "行为",
        "Body" => "枪身",
        "Body 2" => "枪身 2",
        "Body Accessory" => "枪身附件",
        "Body Accessory 2" => "枪身附件 2",
        "Bolt" => "枪机",
        "Boom Sickle" => "爆炸镰刀",
        "Caps" => "瓶盖",
        "Character" => "角色",
        "Double Barrel" => "双枪管",
        "Element" => "元素",
        "Elemental" => "元素",
        "Elemental 2" => "元素 2",
        "Engine" => "引擎",
        "Exhaust" => "排气",
        "Fire Selector" => "射击模式",
        "Foregrip" => "前握把",
        "Front Sight" => "准星",
        "Front Sight 2" => "准星 2",
        "Front Sight 3" => "准星 3",
        "Grip" => "握把",
        "Grip Accessory" => "握把附件",
        "Hammer" => "击锤",
        "Iron Sights" => "机械瞄具",
        "Legendary Ability" => "传奇能力",
        "Legendary Aug" => "传奇强化",
        "Magazine" => "弹匣",
        "Magazine Accessory" => "弹匣附件",
        "Magazine Receiver" => "弹匣机匣",
        "Manufacturer" => "厂商",
        "Material" => "材质",
        "Melee Attachment" => "近战附件",
        "Modtype" => "模组类型",
        "Primary" => "主词条",
        "Radar" => "雷达",
        "Rail" => "导轨",
        "Rarity" => "稀有度",
        "Reload Type" => "装填类型",
        "Scope" => "瞄准镜",
        "Scope Accessory" => "瞄准镜附件",
        "Secondary" => "副词条",
        "Shield Type" => "护盾类型",
        "Shoulder" => "肩托",
        "Sight" => "瞄具",
        "Skills" => "技能",
        "Slide" => "滑套",
        "Starter" => "初始",
        "Stock" => "枪托",
        "Stock Accessory" => "枪托附件",
        "Tk Wave" => "TK 波",
        "Tracking Method" => "追踪方式",
        "Trigger" => "扳机",
        "Underbarrel Type" => "下挂类型",
        "Underbarrel Type 2" => "下挂类型 2",
        "Underbarrel Type 3" => "下挂类型 3",
        "Wire" => "导线",
        "Zip-Rocket Magazine" => "快速火箭弹匣",
        "Zip-Rocket Magazine 2" => "快速火箭弹匣 2",
        _ => return en.to_owned(),
    };

    zh.to_owned()
}
