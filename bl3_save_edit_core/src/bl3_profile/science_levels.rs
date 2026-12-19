use std::fmt::{Display, Formatter};

use anyhow::{bail, Context, Result};

use crate::resources::zh_localization_enabled;

#[derive(Debug, Clone, Default, Eq, PartialEq, Ord, PartialOrd)]
pub struct BorderlandsScienceInfo {
    pub science_level: BorderlandsScienceLevel,
    pub solves: i32,
    pub tokens: i32,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum BorderlandsScienceLevel {
    Claptrap,
    Brick,
    Mordecai,
    Torgue,
    Marcus,
    Ellie,
    Lilith,
    MadMoxxi,
    Tannis,
    TrueTannis,
    None,
}

impl Display for BorderlandsScienceLevel {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = if zh_localization_enabled() {
            match self {
                BorderlandsScienceLevel::Claptrap => "小吵闹",
                BorderlandsScienceLevel::Brick => "布里克",
                BorderlandsScienceLevel::Mordecai => "莫德凯",
                BorderlandsScienceLevel::Torgue => "托格",
                BorderlandsScienceLevel::Marcus => "马库斯",
                BorderlandsScienceLevel::Ellie => "艾莉",
                BorderlandsScienceLevel::Lilith => "莉莉丝",
                BorderlandsScienceLevel::MadMoxxi => "莫西",
                BorderlandsScienceLevel::Tannis => "坦妮丝",
                BorderlandsScienceLevel::TrueTannis => "真·坦妮丝",
                BorderlandsScienceLevel::None => "无",
            }
        } else {
            match self {
                BorderlandsScienceLevel::Claptrap => "Claptrap",
                BorderlandsScienceLevel::Brick => "Brick",
                BorderlandsScienceLevel::Mordecai => "Mordecai",
                BorderlandsScienceLevel::Torgue => "Torgue",
                BorderlandsScienceLevel::Marcus => "Marcus",
                BorderlandsScienceLevel::Ellie => "Ellie",
                BorderlandsScienceLevel::Lilith => "Lilith",
                BorderlandsScienceLevel::MadMoxxi => "Mad Moxxi",
                BorderlandsScienceLevel::Tannis => "Tannis",
                BorderlandsScienceLevel::TrueTannis => "True Tannis",
                BorderlandsScienceLevel::None => "None",
            }
        };

        write!(f, "{}", name)
    }
}

impl std::default::Default for BorderlandsScienceLevel {
    fn default() -> Self {
        Self::Claptrap
    }
}

const BORDERLANDS_SCIENCE_LEVELS: [(i32, BorderlandsScienceLevel); 10] = [
    (5, BorderlandsScienceLevel::Claptrap),
    (10, BorderlandsScienceLevel::Brick),
    (15, BorderlandsScienceLevel::Mordecai),
    (20, BorderlandsScienceLevel::Torgue),
    (25, BorderlandsScienceLevel::Marcus),
    (30, BorderlandsScienceLevel::Ellie),
    (35, BorderlandsScienceLevel::Lilith),
    (40, BorderlandsScienceLevel::MadMoxxi),
    (50, BorderlandsScienceLevel::Tannis),
    (0, BorderlandsScienceLevel::TrueTannis),
];

impl BorderlandsScienceLevel {
    pub const ALL: [BorderlandsScienceLevel; 11] = [
        BorderlandsScienceLevel::None,
        BorderlandsScienceLevel::Claptrap,
        BorderlandsScienceLevel::Brick,
        BorderlandsScienceLevel::Mordecai,
        BorderlandsScienceLevel::Torgue,
        BorderlandsScienceLevel::Marcus,
        BorderlandsScienceLevel::Ellie,
        BorderlandsScienceLevel::Lilith,
        BorderlandsScienceLevel::MadMoxxi,
        BorderlandsScienceLevel::Tannis,
        BorderlandsScienceLevel::TrueTannis,
    ];

    pub fn from_solves(progression: &[i32]) -> Result<BorderlandsScienceLevel> {
        for (i, completions) in progression.iter().enumerate() {
            let (required_completions, science_level) =
                BORDERLANDS_SCIENCE_LEVELS.get(i).with_context(|| {
                    format!("Failed to read Borderlands Science Level for index: {}", i)
                })?;

            if completions < required_completions || *required_completions == 0 {
                return Ok(science_level.to_owned());
            }
        }

        bail!("Failed to read Borderlands Science Level.")
    }

    pub fn progression(&self) -> Vec<i32> {
        if *self == BorderlandsScienceLevel::None {
            return Vec::new();
        }

        let required_level_index = BORDERLANDS_SCIENCE_LEVELS
            .iter()
            .position(|(_, l)| l == self)
            .expect("Failed to find corresponding Borderlands Science Level");

        let mut levels = BORDERLANDS_SCIENCE_LEVELS[0..required_level_index]
            .iter()
            .map(|(i, _)| *i)
            .collect::<Vec<_>>();

        levels.resize(BORDERLANDS_SCIENCE_LEVELS.len(), 0);

        levels
    }
}

#[cfg(test)]
mod tests {
    use crate::bl3_profile::science_levels::BorderlandsScienceLevel;

    #[test]
    pub fn test_science_level_progression() {
        assert_eq!(
            BorderlandsScienceLevel::None.progression(),
            Vec::<i32>::new()
        );
        assert_eq!(
            BorderlandsScienceLevel::Claptrap.progression(),
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Brick.progression(),
            vec![5, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Mordecai.progression(),
            vec![5, 10, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Torgue.progression(),
            vec![5, 10, 15, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Marcus.progression(),
            vec![5, 10, 15, 20, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Ellie.progression(),
            vec![5, 10, 15, 20, 25, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Lilith.progression(),
            vec![5, 10, 15, 20, 25, 30, 0, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::MadMoxxi.progression(),
            vec![5, 10, 15, 20, 25, 30, 35, 0, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::Tannis.progression(),
            vec![5, 10, 15, 20, 25, 30, 35, 40, 0, 0]
        );
        assert_eq!(
            BorderlandsScienceLevel::TrueTannis.progression(),
            vec![5, 10, 15, 20, 25, 30, 35, 40, 50, 0]
        );
    }
}
