use crate::i18n::tr;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum AvailablePartType {
    Parts,
    Anointments,
}

impl std::fmt::Display for AvailablePartType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                AvailablePartType::Parts => tr("Available Parts", "可用配件"),
                AvailablePartType::Anointments => tr("Available Anointments", "可用受福"),
            }
        )
    }
}

impl std::default::Default for AvailablePartType {
    fn default() -> Self {
        Self::Parts
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum CurrentPartType {
    Parts,
    Anointments,
}

impl std::fmt::Display for CurrentPartType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                CurrentPartType::Parts => tr("Current Parts", "当前配件"),
                CurrentPartType::Anointments => tr("Current Anointments", "当前受福"),
            }
        )
    }
}

impl std::default::Default for CurrentPartType {
    fn default() -> Self {
        Self::Parts
    }
}
