use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AnalyticsGoalType {
    #[serde(rename = "event")]
    #[default]
    Event,
    #[serde(rename = "page")]
    Page,
}

impl AnalyticsGoalType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            AnalyticsGoalType::Event => "event",
            AnalyticsGoalType::Page => "page",
        }
    }
}

impl std::fmt::Display for AnalyticsGoalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
