use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageRange {
    #[serde(rename = "24h")]
    TwentyFourHours,
    #[serde(rename = "30d")]
    #[default]
    ThirtyDays,
    #[serde(rename = "90d")]
    NinetyDays,
}

impl UsageRange {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            UsageRange::TwentyFourHours => "24h",
            UsageRange::ThirtyDays => "30d",
            UsageRange::NinetyDays => "90d",
        }
    }
}

impl std::fmt::Display for UsageRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
