//! SsoDomainList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// SSO domains list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SsoDomainList {
    /// Total number of domains that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of domains.
    #[serde(rename = "domains")]
    #[serde(default = "default_domains")]
    pub domains: Vec<crate::models::SsoDomain>,
}

fn default_total() -> i64 {
    0
}

fn default_domains() -> Vec<crate::models::SsoDomain> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SsoDomainList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get domains
    pub fn domains(&self) -> &Vec<crate::models::SsoDomain> {
        &self.domains
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_domain_list_creation() {
        let _model = <SsoDomainList as Default>::default();
        let _ = _model.total();
        let _ = _model.domains();
    }

    #[test]
    fn test_sso_domain_list_serialization() {
        let model = <SsoDomainList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SsoDomainList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
