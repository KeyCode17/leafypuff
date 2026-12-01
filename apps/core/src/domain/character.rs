use serde::{Deserialize, Serialize};

use super::error::{CoreError, ERR_CHARACTER_UNKNOWN};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Character {
    #[default]
    Bunny,
    Cat,
    Turtle,
}

impl Character {
    pub const ALL: [Self; 3] = [Self::Bunny, Self::Cat, Self::Turtle];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bunny => "bunny",
            Self::Cat => "cat",
            Self::Turtle => "turtle",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, CoreError> {
        Self::ALL
            .into_iter()
            .find(|character| character.as_str() == raw)
            .ok_or_else(|| CoreError::Invalid(format!("{ERR_CHARACTER_UNKNOWN}: {raw}")))
    }

    pub fn read(raw: Option<&str>) -> Self {
        raw.and_then(|id| Self::parse(id).ok()).unwrap_or_default()
    }
}
