//! SandboxList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandboxes list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxList {
    /// Total number of sandboxes that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of sandboxes.
    #[serde(rename = "sandboxes")]
    #[serde(default = "default_sandboxes")]
    pub sandboxes: Vec<crate::models::Sandbox>,
}

fn default_total() -> i64 {
    0
}

fn default_sandboxes() -> Vec<crate::models::Sandbox> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SandboxList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get sandboxes
    pub fn sandboxes(&self) -> &Vec<crate::models::Sandbox> {
        &self.sandboxes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_list_creation() {
        let _model = <SandboxList as Default>::default();
        let _ = _model.total();
        let _ = _model.sandboxes();
    }

    #[test]
    fn test_sandbox_list_serialization() {
        let model = <SandboxList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
