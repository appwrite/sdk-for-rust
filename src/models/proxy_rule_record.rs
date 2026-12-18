//! ProxyRuleRecord model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// RuleRecord
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ProxyRuleRecord {
    /// Record check ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Record check creation date in ISO 8601 format. The date the record type was
    /// first checked for the rule.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Record check update date in ISO 8601 format. The date DNS was last checked
    /// for this record.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// DNS record type. Possible values are "CNAME", "A", "AAAA", "CAA", or "TXT".
    /// A TXT record is the domain's ownership proof: it lives at
    /// `_appwrite.<name>` and holds the ID of the project the domain belongs to.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Hostname the record was looked up for. A CAA record that blocks the
    /// certificate names the parent it was found on. A TXT record names the
    /// domain, and is looked up at `_appwrite.<name>`.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Value the record is expected to have.
    #[serde(rename = "expected")]
    #[serde(default = "default_expected")]
    pub expected: String,
    /// Values DNS returned for the record type when last checked, at most 10.
    /// Empty when none were found.
    #[serde(rename = "current")]
    #[serde(default = "default_current")]
    pub current: Vec<String>,
    /// What each region saw, when the record was checked from several. A record
    /// some regions see and others do not yet is still propagating. Empty when it
    /// was checked from one region only.
    #[serde(rename = "regions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regions: Option<Vec<crate::models::ProxyRuleRecordRegion>>,
    /// Check status. Possible values are "verified" when the expected value was
    /// found, "missing" when no record of the type exists yet, "mismatch" when
    /// records exist but none has the expected value, "misplaced" when no record
    /// exists but one was found at the domain followed by its zone, as DNS
    /// providers do when the full domain is entered as the host, or "failed" when
    /// the lookup itself failed.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Why the check did not pass. Empty when verified.
    #[serde(rename = "message")]
    #[serde(default = "default_message")]
    pub message: String,
    /// Whether the record must be verified on its own. Records that are not
    /// required are alternatives: the domain passes when any one of them is
    /// verified.
    #[serde(rename = "required")]
    #[serde(default = "default_required")]
    pub required: bool,
}

fn default_id() -> String {
    "".to_string()
}

fn default_created_at() -> String {
    "".to_string()
}

fn default_updated_at() -> String {
    "".to_string()
}

fn default_type() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_expected() -> String {
    "".to_string()
}

fn default_current() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_status() -> String {
    "".to_string()
}

fn default_message() -> String {
    "".to_string()
}

fn default_required() -> bool {
    false
}

impl ProxyRuleRecord {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get created_at
    pub fn created_at(&self) -> &String {
        &self.created_at
    }

    /// Get updated_at
    pub fn updated_at(&self) -> &String {
        &self.updated_at
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get expected
    pub fn expected(&self) -> &String {
        &self.expected
    }

    /// Get current
    pub fn current(&self) -> &Vec<String> {
        &self.current
    }

    /// Set regions
    pub fn set_regions(mut self, regions: Vec<crate::models::ProxyRuleRecordRegion>) -> Self {
        self.regions = Some(regions);
        self
    }

    /// Get regions
    pub fn regions(&self) -> Option<&Vec<crate::models::ProxyRuleRecordRegion>> {
        self.regions.as_ref()
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get message
    pub fn message(&self) -> &String {
        &self.message
    }

    /// Get required
    pub fn required(&self) -> &bool {
        &self.required
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_rule_record_creation() {
        let _model = <ProxyRuleRecord as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.r#type();
        let _ = _model.name();
        let _ = _model.expected();
        let _ = _model.current();
        let _ = _model.status();
        let _ = _model.message();
        let _ = _model.required();
    }

    #[test]
    fn test_proxy_rule_record_serialization() {
        let model = <ProxyRuleRecord as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ProxyRuleRecord, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
