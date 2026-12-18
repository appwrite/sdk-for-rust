//! SsoProviderList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// SSO providers list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SsoProviderList {
    /// Total number of providers that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of providers.
    #[serde(rename = "providers")]
    #[serde(default = "default_providers")]
    pub providers: Vec<crate::models::SsoProvider>,
}

fn default_total() -> i64 {
    0
}

fn default_providers() -> Vec<crate::models::SsoProvider> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SsoProviderList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get providers
    pub fn providers(&self) -> &Vec<crate::models::SsoProvider> {
        &self.providers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_provider_list_creation() {
        let _model = <SsoProviderList as Default>::default();
        let _ = _model.total();
        let _ = _model.providers();
    }

    #[test]
    fn test_sso_provider_list_serialization() {
        let model = <SsoProviderList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SsoProviderList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
