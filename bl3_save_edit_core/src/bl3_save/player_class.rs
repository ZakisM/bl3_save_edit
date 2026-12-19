use std::fmt::{Display, Formatter};

use strum::{EnumMessage, EnumString};

use crate::resources::zh_localization_enabled;

#[derive(Clone, Copy, Debug, EnumString, EnumMessage, Eq, PartialEq, Ord, PartialOrd)]
pub enum PlayerClass {
    #[strum(
        serialize = "/Game/PlayerCharacters/Beastmaster/PlayerClassId_Beastmaster.PlayerClassId_Beastmaster"
    )]
    BeastMaster,
    #[strum(
        serialize = "/Game/PlayerCharacters/Gunner/PlayerClassId_Gunner.PlayerClassId_Gunner"
    )]
    Gunner,
    #[strum(
        serialize = "/Game/PlayerCharacters/Operative/PlayerClassId_Operative.PlayerClassId_Operative"
    )]
    Operative,
    #[strum(
        serialize = "/Game/PlayerCharacters/SirenBrawler/PlayerClassId_Siren.PlayerClassId_Siren"
    )]
    Siren,
}

impl Default for PlayerClass {
    fn default() -> Self {
        Self::BeastMaster
    }
}

impl PlayerClass {
    pub const ALL: [PlayerClass; 4] = [
        PlayerClass::BeastMaster,
        PlayerClass::Gunner,
        PlayerClass::Operative,
        PlayerClass::Siren,
    ];

    /// English identifier used to match class names inside game data identifiers.
    pub fn ident(&self) -> &'static str {
        match self {
            PlayerClass::BeastMaster => "Beastmaster",
            PlayerClass::Gunner => "Gunner",
            PlayerClass::Operative => "Operative",
            PlayerClass::Siren => "Siren",
        }
    }
}

impl Display for PlayerClass {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            PlayerClass::BeastMaster => {
                if zh_localization_enabled() { "兽王" } else { "Beastmaster" }
            }
            PlayerClass::Gunner => {
                if zh_localization_enabled() { "枪手" } else { "Gunner" }
            }
            PlayerClass::Operative => {
                if zh_localization_enabled() { "特工" } else { "Operative" }
            }
            PlayerClass::Siren => {
                if zh_localization_enabled() { "魔女" } else { "Siren" }
            }
        };

        write!(f, "{}", name)
    }
}
