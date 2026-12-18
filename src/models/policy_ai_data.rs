//! PolicyAiData model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Policy AI Data
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PolicyAiData {
    /// Policy ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Whether models that may keep the data may be used.
    #[serde(rename = "retention")]
    #[serde(default = "default_retention")]
    pub retention: bool,
    /// Regions models must run in. Empty when any region is allowed.
    #[serde(rename = "regions")]
    #[serde(default = "default_regions")]
    pub regions: Vec<crate::enums::AIRegion>,
    /// Whether models that may train on the data may be used.
    #[serde(rename = "training")]
    #[serde(default = "default_training")]
    pub training: bool,
}

fn default_id() -> String {
    "".to_string()
}

fn default_retention() -> bool {
    true
}

fn default_regions() -> Vec<crate::enums::AIRegion> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_training() -> bool {
    true
}

impl PolicyAiData {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get retention
    pub fn retention(&self) -> &bool {
        &self.retention
    }

    /// Get regions
    pub fn regions(&self) -> &Vec<crate::enums::AIRegion> {
        &self.regions
    }

    /// Get training
    pub fn training(&self) -> &bool {
        &self.training
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_ai_data_creation() {
        let _model = <PolicyAiData as Default>::default();
        let _ = _model.id();
        let _ = _model.retention();
        let _ = _model.regions();
        let _ = _model.training();
    }

    #[test]
    fn test_policy_ai_data_serialization() {
        let model = <PolicyAiData as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PolicyAiData, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
