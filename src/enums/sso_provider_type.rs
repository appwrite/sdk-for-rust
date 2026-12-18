use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SsoProviderType {
    #[serde(rename = "oidc")]
    #[default]
    Oidc,
}

impl SsoProviderType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            SsoProviderType::Oidc => "oidc",
        }
    }
}

impl std::fmt::Display for SsoProviderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
