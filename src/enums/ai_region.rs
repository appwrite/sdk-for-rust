use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AIRegion {
    #[serde(rename = "eu")]
    #[default]
    Eu,
    #[serde(rename = "us")]
    Us,
    #[serde(rename = "uk")]
    Uk,
    #[serde(rename = "ca")]
    Ca,
    #[serde(rename = "au")]
    Au,
    #[serde(rename = "jp")]
    Jp,
    #[serde(rename = "sg")]
    Sg,
    #[serde(rename = "in")]
    In,
}

impl AIRegion {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            AIRegion::Eu => "eu",
            AIRegion::Us => "us",
            AIRegion::Uk => "uk",
            AIRegion::Ca => "ca",
            AIRegion::Au => "au",
            AIRegion::Jp => "jp",
            AIRegion::Sg => "sg",
            AIRegion::In => "in",
        }
    }
}

impl std::fmt::Display for AIRegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
