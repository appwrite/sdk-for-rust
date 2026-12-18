//! RuntimeLogList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Runtime log list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct RuntimeLogList {
    /// Total number of logs that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of logs.
    #[serde(rename = "logs")]
    #[serde(default = "default_logs")]
    pub logs: Vec<crate::models::RuntimeLog>,
}

fn default_total() -> i64 {
    0
}

fn default_logs() -> Vec<crate::models::RuntimeLog> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl RuntimeLogList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get logs
    pub fn logs(&self) -> &Vec<crate::models::RuntimeLog> {
        &self.logs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runtime_log_list_creation() {
        let _model = <RuntimeLogList as Default>::default();
        let _ = _model.total();
        let _ = _model.logs();
    }

    #[test]
    fn test_runtime_log_list_serialization() {
        let model = <RuntimeLogList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<RuntimeLogList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
