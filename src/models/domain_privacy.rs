//! DomainPrivacy model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// domainPrivacy
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DomainPrivacy {
    /// Whether the registrant's contact details are hidden in WHOIS.
    #[serde(rename = "enabled")]
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    false
}

impl DomainPrivacy {
    /// Get enabled
    pub fn enabled(&self) -> &bool {
        &self.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_privacy_creation() {
        let _model = <DomainPrivacy as Default>::default();
        let _ = _model.enabled();
    }

    #[test]
    fn test_domain_privacy_serialization() {
        let model = <DomainPrivacy as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DomainPrivacy, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
