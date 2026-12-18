//! ProxyRuleRecordRegion model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// RuleRecordRegion
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ProxyRuleRecordRegion {
    /// Region ID.
    #[serde(rename = "id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Region name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// What the region saw. Possible values are "verified" when it found the
    /// expected value, "missing" when it found no record of the type, "mismatch"
    /// when it found records without the expected value, or "failed" when its
    /// lookup failed.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Values the region found for the record type, at most 10. Empty when it
    /// found none.
    #[serde(rename = "current")]
    #[serde(default = "default_current")]
    pub current: Vec<String>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_current() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl ProxyRuleRecordRegion {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get current
    pub fn current(&self) -> &Vec<String> {
        &self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_rule_record_region_creation() {
        let _model = <ProxyRuleRecordRegion as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.status();
        let _ = _model.current();
    }

    #[test]
    fn test_proxy_rule_record_region_serialization() {
        let model = <ProxyRuleRecordRegion as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ProxyRuleRecordRegion, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
