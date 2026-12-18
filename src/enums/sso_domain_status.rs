use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SsoDomainStatus {
    #[serde(rename = "unverified")]
    #[default]
    Unverified,
    #[serde(rename = "verified")]
    Verified,
}

impl SsoDomainStatus {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            SsoDomainStatus::Unverified => "unverified",
            SsoDomainStatus::Verified => "verified",
        }
    }
}

impl std::fmt::Display for SsoDomainStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
