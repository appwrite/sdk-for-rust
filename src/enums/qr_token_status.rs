use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum QRTokenStatus {
    #[serde(rename = "approved")]
    #[default]
    Approved,
    #[serde(rename = "rejected")]
    Rejected,
}

impl QRTokenStatus {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            QRTokenStatus::Approved => "approved",
            QRTokenStatus::Rejected => "rejected",
        }
    }
}

impl std::fmt::Display for QRTokenStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
