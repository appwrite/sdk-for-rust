//! SandboxPortList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox ports list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxPortList {
    /// Total number of ports that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of ports.
    #[serde(rename = "ports")]
    #[serde(default = "default_ports")]
    pub ports: Vec<crate::models::SandboxPort>,
}

fn default_total() -> i64 {
    0
}

fn default_ports() -> Vec<crate::models::SandboxPort> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SandboxPortList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get ports
    pub fn ports(&self) -> &Vec<crate::models::SandboxPort> {
        &self.ports
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_port_list_creation() {
        let _model = <SandboxPortList as Default>::default();
        let _ = _model.total();
        let _ = _model.ports();
    }

    #[test]
    fn test_sandbox_port_list_serialization() {
        let model = <SandboxPortList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxPortList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
