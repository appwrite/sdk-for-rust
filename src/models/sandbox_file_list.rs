//! SandboxFileList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox files list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxFileList {
    /// Total number of files that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of files.
    #[serde(rename = "files")]
    #[serde(default = "default_files")]
    pub files: Vec<crate::models::SandboxFile>,
}

fn default_total() -> i64 {
    0
}

fn default_files() -> Vec<crate::models::SandboxFile> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SandboxFileList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get files
    pub fn files(&self) -> &Vec<crate::models::SandboxFile> {
        &self.files
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_file_list_creation() {
        let _model = <SandboxFileList as Default>::default();
        let _ = _model.total();
        let _ = _model.files();
    }

    #[test]
    fn test_sandbox_file_list_serialization() {
        let model = <SandboxFileList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxFileList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
