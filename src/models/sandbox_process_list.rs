//! SandboxProcessList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox processes list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxProcessList {
    /// Total number of processes that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of processes.
    #[serde(rename = "processes")]
    #[serde(default = "default_processes")]
    pub processes: Vec<crate::models::SandboxProcess>,
}

fn default_total() -> i64 {
    0
}

fn default_processes() -> Vec<crate::models::SandboxProcess> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SandboxProcessList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get processes
    pub fn processes(&self) -> &Vec<crate::models::SandboxProcess> {
        &self.processes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_process_list_creation() {
        let _model = <SandboxProcessList as Default>::default();
        let _ = _model.total();
        let _ = _model.processes();
    }

    #[test]
    fn test_sandbox_process_list_serialization() {
        let model = <SandboxProcessList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxProcessList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
