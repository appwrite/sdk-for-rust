//! FunctionFrameworkList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Function Frameworks List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct FunctionFrameworkList {
    /// Total number of frameworks that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of frameworks.
    #[serde(rename = "frameworks")]
    #[serde(default = "default_frameworks")]
    pub frameworks: Vec<crate::models::FunctionFramework>,
}

fn default_total() -> i64 {
    0
}

fn default_frameworks() -> Vec<crate::models::FunctionFramework> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl FunctionFrameworkList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get frameworks
    pub fn frameworks(&self) -> &Vec<crate::models::FunctionFramework> {
        &self.frameworks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_framework_list_creation() {
        let _model = <FunctionFrameworkList as Default>::default();
        let _ = _model.total();
        let _ = _model.frameworks();
    }

    #[test]
    fn test_function_framework_list_serialization() {
        let model = <FunctionFrameworkList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<FunctionFrameworkList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
